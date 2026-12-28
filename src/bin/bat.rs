use bat::{
    get_endpoint_path, get_terminal_size, is_debug_enabled, parse_idle_timeout, read_frame, write_frame, Frame, pollfd, POLLIN,
    SIGWINCH, SigAction, FRAME_KIND_DATA, FRAME_KIND_CONTROL, FRAME_KIND_STDERR, Termios, TCSANOW,
    IGNBRK, BRKINT, PARMRK, ISTRIP, INLCR, IGNCR, ICRNL, IXON, OPOST, ECHO, ECHONL,
    ICANON, ISIG, IEXTEN, CSIZE, PARENB, CS8, VMIN, VTIME,
};
use bat::terminal_modes::TerminalModes;
use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

/// Input blocks that may be on their way to the session.
const INPUT_WINDOW: usize = 8;

static SIGNAL_PIPE: AtomicI32 = AtomicI32::new(-1);
static STOP_FLAG: AtomicI32 = AtomicI32::new(0);

struct TerminalRestorer {
    original_mode: Option<Termios>,
    modes: TerminalModes,
}

impl TerminalRestorer {
    // The session's PTY does all line editing, echo and signals, so this terminal
    // must pass every byte through unchanged, including replies such as ESC[row;colR.
    fn enter_raw_mode() -> Self {
        let mut termios = unsafe { std::mem::zeroed() };
        if unsafe { isatty(0) == 0 || isatty(1) == 0 || tcgetattr(0, &mut termios) != 0 } {
            return Self { original_mode: None, modes: TerminalModes::default() };
        }
        let original_mode = Some(termios.clone());
        termios.c_iflag &= !(IGNBRK | BRKINT | PARMRK | ISTRIP | INLCR | IGNCR | ICRNL | IXON);
        termios.c_oflag &= !OPOST;
        termios.c_lflag &= !(ECHO | ECHONL | ICANON | ISIG | IEXTEN);
        termios.c_cflag &= !(CSIZE | PARENB);
        termios.c_cflag |= CS8;
        termios.c_cc[VMIN] = 1;
        termios.c_cc[VTIME] = 0;
        if unsafe { tcsetattr(0, TCSANOW, &termios) } != 0 {
            eprintln!("Failed to enable raw terminal mode: {}", std::io::Error::last_os_error());
        }
        Self { original_mode, modes: TerminalModes::default() }
    }
}

impl Drop for TerminalRestorer {
    fn drop(&mut self) {
        // A program that disappears cannot undo what it did to the terminal emulator.
        let revert = self.modes.revert();
        if !revert.is_empty() && unsafe { isatty(1) } != 0 {
            let mut stdout = std::io::stdout();
            let _ = stdout.write_all(revert.as_bytes());
            let _ = stdout.flush();
        }
        if let Some(old) = self.original_mode.take() {
            unsafe { tcsetattr(0, TCSANOW, &old) };
        }
    }
}

extern "C" fn handle_sigwinch(_: i32) {
    let fd = SIGNAL_PIPE.load(Ordering::SeqCst);
    if fd >= 0 {
        let buf = [0u8; 1];
        unsafe { libc_write(fd, buf.as_ptr(), 1) };
    }
}

extern "C" fn handle_stop(signal: i32) {
    STOP_FLAG.store(signal, Ordering::SeqCst);
    let fd = SIGNAL_PIPE.load(Ordering::SeqCst);
    if fd >= 0 {
        let buf = [0u8; 1];
        unsafe { libc_write(fd, buf.as_ptr(), 1) };
    }
}

extern "C" {
    #[link_name = "write"]
    fn libc_write(fd: i32, buf: *const u8, count: usize) -> isize;
    #[link_name = "read"]
    fn libc_read(fd: i32, buf: *mut u8, count: usize) -> isize;
    fn pipe(pipefd: *mut i32) -> i32;
    fn poll(fds: *mut pollfd, nfds: usize, timeout: i32) -> i32;
    fn sigaction(sig: i32, act: *const SigAction, oact: *mut SigAction) -> i32;
    fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
    fn isatty(fd: i32) -> i32;
}

const HELP: &str = "\
Usage: bat [--idle-timeout <SECONDS>] [-c <COMMAND> | -k <COMMAND> |
           PROGRAM [ARGS]...]

Without a command, bat starts an interactive shell, or reads commands from
standard input when that is redirected.

Command forms:
  -c <COMMAND> [ARGS]...   Run a command string and exit; ARGS become $1, $2, ...
  -k <COMMAND> [ARGS]...   Run a command string, then stay in the shell
  PROGRAM [ARGS]...        Run one program with exactly these arguments

The command language is currently that of `sh`; the batch interpreter is not
implemented yet.

Options:
  --idle-timeout <SECONDS>  Daemon idle timeout, 0 to 604800; without a command
                            only the running daemon is updated
  -h, --help                Show this help
  -v, --version             Show version information

Environment:
  BAT_IDLE_TIMEOUT_SECS     Idle timeout for a daemon that bat starts
  BAT_RUNTIME_DIR           Directory with the daemon's socket and log
  BAT_DEBUG                 Set to 1 for diagnostic messages

The exit status is that of the command, or 128 plus the signal number when a
signal ended the command or bat.
";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut idle_timeout_update: Option<Duration> = None;
    let mut session_args: Vec<String> = Vec::new();
    let mut index = 1;
    while index < args.len() && args[index] == "--idle-timeout" {
            let value = args.get(index + 1).ok_or_else(|| {
                "BAT_IDLE_TIMEOUT_SECS must be ASCII decimal seconds from 0 to 604800"
            });
            let value = match value {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("{}", error);
                    std::process::exit(1);
                }
            };
            match parse_idle_timeout(Some(std::ffi::OsStr::new(value))) {
                Ok(timeout) => idle_timeout_update = Some(timeout),
                Err(error) => {
                    eprintln!("{}", error);
                    std::process::exit(1);
                }
            }
            index += 2;
    }
    session_args.extend_from_slice(&args[index..]);

    // Help and version are answered locally, without a daemon.
    match session_args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            print!("{}", HELP);
            std::process::exit(0);
        }
        Some("-v" | "--version") => {
            println!("bat 0.1.0");
            std::process::exit(0);
        }
        _ => {}
    }

    let standalone_update = idle_timeout_update.is_some() && session_args.is_empty();
    let mut stream = match if standalone_update {
        connect_existing_daemon()
    } else {
        connect_to_daemon()
    } {
        Ok(stream) => stream,
        Err(error) => {
            eprintln!("Failed to connect to or start daemon: {}", error);
            std::process::exit(1);
        }
    };

    if let Some(timeout) = idle_timeout_update {
        let seconds = timeout.as_secs();
        let mode = if standalone_update { "CONTROL" } else { "SESSION" };
        let msg = format!("SET_IDLE_TIMEOUT {} {}", mode, seconds);
        if let Err(error) = stream.set_read_timeout(Some(Duration::from_secs(5))) {
            eprintln!("Failed to configure idle timeout request: {}", error);
            std::process::exit(1);
        }
        if let Err(error) = write_frame(
            &mut stream,
            &Frame::new(FRAME_KIND_CONTROL, msg.into_bytes()),
        ) {
            eprintln!("Failed to apply idle timeout: {}", error);
            std::process::exit(1);
        }
        match read_frame(&mut stream) {
            Ok(frame) if frame.kind == FRAME_KIND_CONTROL
                && String::from_utf8_lossy(&frame.payload).trim() == "IDLE_TIMEOUT_OK" => {}
            Ok(frame) => {
                let msg = String::from_utf8_lossy(&frame.payload);
                eprintln!("Failed to apply idle timeout: {}", msg);
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!("Failed to apply idle timeout: {}", error);
                std::process::exit(1);
            }
        }
        if standalone_update {
            std::process::exit(0);
        }
        if let Err(error) = stream.set_read_timeout(None) {
            eprintln!("Failed to configure session connection: {}", error);
            std::process::exit(1);
        }
    }

    let is_tty = unsafe { isatty(0) } != 0;
    let terminal = is_tty && unsafe { isatty(1) } != 0;
    let stderr_tty = unsafe { isatty(2) } != 0;
    let debug = is_debug_enabled();

    let mut pipefds = [0i32; 2];
    unsafe { pipe(pipefds.as_mut_ptr()) };
    SIGNAL_PIPE.store(pipefds[1], Ordering::SeqCst);

    let mut sa: SigAction = unsafe { std::mem::zeroed() };
    sa.sa_handler = Some(handle_sigwinch);
    unsafe { sigaction(SIGWINCH, &sa, std::ptr::null_mut()) };

    let mut sa_stop: SigAction = unsafe { std::mem::zeroed() };
    sa_stop.sa_handler = Some(handle_stop);
    unsafe {
        sigaction(1, &sa_stop, std::ptr::null_mut()); // SIGHUP
        sigaction(2, &sa_stop, std::ptr::null_mut()); // SIGINT
        sigaction(3, &sa_stop, std::ptr::null_mut()); // SIGQUIT
        sigaction(15, &sa_stop, std::ptr::null_mut()); // SIGTERM
    }

    // Send initial size if TTY
    if is_tty {
        if let Ok(size) = get_terminal_size(0) {
            let msg = format!("WINCH {} {} {} {}", size.rows, size.cols, size.xpixel, size.ypixel);
            let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, msg.into_bytes()));
        }
    }

    let streams = format!("STREAMS {} {}", u8::from(terminal), u8::from(stderr_tty));
    let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, streams.into_bytes()));

    if debug {
        eprintln!("[DEBUG] Sending invocation");
    }

    // Send invocation: INVOKE\0cwd\0argc(4)argv0\0...envc(4)key=val\0...
    let cwd = std::env::current_dir().unwrap_or_default().to_string_lossy().to_string();
    let mut invoke_payload = b"INVOKE\0".to_vec();
    invoke_payload.extend_from_slice(cwd.as_bytes());
    invoke_payload.push(0);
    
    let argc = session_args.len() as u32;
    invoke_payload.extend_from_slice(&argc.to_le_bytes());
    for arg in &session_args {
        invoke_payload.extend_from_slice(arg.as_bytes());
        invoke_payload.push(0);
    }
    
    let env_vars: Vec<(String, String)> = std::env::vars().collect();
    let envc = env_vars.len() as u32;
    invoke_payload.extend_from_slice(&envc.to_le_bytes());
    for (key, val) in env_vars {
        invoke_payload.extend_from_slice(key.as_bytes());
        invoke_payload.push(b'=');
        invoke_payload.extend_from_slice(val.as_bytes());
        invoke_payload.push(0);
    }
    
    if debug {
        eprintln!("[DEBUG] Invoking: cwd={:?}, argc={}, envc={}", cwd, argc, envc);
    }
    let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, invoke_payload));

    let mut restorer = TerminalRestorer::enter_raw_mode();

    let stdin_fd = 0;
    let mut poll_fds = [
        pollfd {
            fd: stdin_fd,
            events: POLLIN,
            revents: 0,
        },
        pollfd {
            fd: pipefds[0],
            events: POLLIN,
            revents: 0,
        },
        pollfd {
            fd: stream.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        },
    ];

    let mut buf = [0u8; 32 * 1024];
    let mut stdin_open = true;
    let mut unacknowledged = 0usize;
    loop {
        let signal = STOP_FLAG.load(Ordering::SeqCst);
        if signal != 0 {
            // Closing the connection makes the daemon end the command.
            drop(restorer);
            std::process::exit(128 + signal);
        }

        // Stop reading while the session is behind, so that we keep receiving output.
        poll_fds[0].fd = if stdin_open && unacknowledged < INPUT_WINDOW { stdin_fd } else { -1 };
        let res = unsafe { poll(poll_fds.as_mut_ptr(), 3, -1) };
        if res < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }

        if poll_fds[2].revents & POLLIN != 0 {
            // Data from stream or EOF
            match read_frame(&mut stream) {
                Ok(frame) => {
                    if debug {
                        eprintln!("[DEBUG] Recv frame: kind={}, size={}", frame.kind, frame.payload.len());
                    }
                    if frame.kind == FRAME_KIND_CONTROL {
                        let msg = String::from_utf8_lossy(&frame.payload);
                        if let Some(code) = msg.strip_prefix("EXIT_STATUS ") {
                            let code: i32 = code.parse().unwrap_or(0);
                            drop(restorer);
                            std::process::exit(code);
                        } else if let Some(error) = msg.strip_prefix("ERROR ") {
                            drop(restorer);
                            eprintln!("Session error: {}", error);
                            std::process::exit(1);
                        } else if msg == "STDIN_ACK" {
                            unacknowledged = unacknowledged.saturating_sub(1);
                        }
                    } else {
                        let written = if frame.kind == FRAME_KIND_STDERR {
                            if stderr_tty {
                                restorer.modes.observe(&frame.payload);
                            }
                            std::io::stderr().write_all(&frame.payload)
                        } else {
                            restorer.modes.observe(&frame.payload);
                            let mut stdout = std::io::stdout();
                            stdout.write_all(&frame.payload).and_then(|()| stdout.flush())
                        };
                        if let Err(error) = written {
                            // Leaving ends the command, as a closed pipe does in a shell.
                            drop(restorer);
                            if error.kind() == std::io::ErrorKind::BrokenPipe {
                                std::process::exit(128 + 13);
                            }
                            eprintln!("bat: failed to write output: {}", error);
                            std::process::exit(1);
                        }
                    }
                }
                // The session always reports EXIT_STATUS or ERROR before closing normally.
                Err(_) => {
                    drop(restorer);
                    eprintln!("bat: the connection to the session was lost");
                    std::process::exit(1);
                }
            }
        }

        if poll_fds[1].revents & POLLIN != 0 {
            let mut tmp = [0u8; 1];
            unsafe { libc_read(pipefds[0], tmp.as_mut_ptr(), 1) };
            if is_tty {
                if let Ok(size) = get_terminal_size(0) {
                    let msg = format!("WINCH {} {} {} {}", size.rows, size.cols, size.xpixel, size.ypixel);
                    let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, msg.into_bytes()));
                }
            }
        }

        // A closed pipe reports only POLLHUP.
        if poll_fds[0].revents != 0 {
            // Not std::io::stdin(): its buffer can hold bytes that poll() no longer reports.
            let n = unsafe { libc_read(stdin_fd, buf.as_mut_ptr(), buf.len()) };
            if n > 0 {
                if debug {
                    eprintln!("[DEBUG] Send data frame: size={}", n);
                }
                let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_DATA, buf[..n as usize].to_vec()));
                unacknowledged += 1;
            } else if n == 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, b"STDIN_EOF".to_vec()));
                stdin_open = false;
            }
        }
    }
}

fn connect_existing_daemon() -> Result<UnixStream, String> {
    let path = get_endpoint_path()?;
    UnixStream::connect(&path)
        .map_err(|error| format!("No running daemon available: {}", error))
}

fn connect_to_daemon() -> Result<UnixStream, String> {
    let path = get_endpoint_path()?;

    // Attempt 1: connect to existing
    if let Ok(stream) = UnixStream::connect(&path) {
        return Ok(stream);
    }

    // Failed: start the daemon
    start_daemon()?;

    // Attempt 2: wait boundedly for readiness
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(5);

    while start.elapsed() < timeout {
        match UnixStream::connect(&path) {
            Ok(stream) => return Ok(stream),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound || e.kind() == std::io::ErrorKind::ConnectionRefused => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => return Err(format!("Unexpected error connecting: {}", e)),
        }
    }

    Err("Timed out waiting for daemon socket".to_string())
}

fn start_daemon() -> Result<(), String> {
    let idle_timeout = parse_idle_timeout(std::env::var_os("BAT_IDLE_TIMEOUT_SECS").as_deref())?;
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not find own executable: {}", e))?;
    let bin_dir = current_exe.parent().ok_or("Could not find binary directory")?;
    let batd_path = bin_dir.join("batd");
    let session_path = bin_dir.join("bat-session");

    if !batd_path.exists() {
        return Err(format!("Daemon binary not found at {:?}", batd_path));
    }

    let mut command = std::process::Command::new(batd_path);
    command.arg(session_path);
    if idle_timeout.is_zero() {
        command.arg("--await-first-client");
    }
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn daemon: {}", e))?;

    Ok(())
}
