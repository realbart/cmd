use bat::{
    get_endpoint_path, get_terminal_size, read_frame, write_frame, Frame, pollfd, POLLIN,
    SIGWINCH, SigAction, FRAME_KIND_DATA, FRAME_KIND_CONTROL, Termios, TCSANOW,
    IGNBRK, BRKINT, PARMRK, ISTRIP, INLCR, IGNCR, ICRNL, IXON, OPOST, ECHO, ECHONL,
    ICANON, ISIG, IEXTEN, CSIZE, PARENB, CS8, VMIN, VTIME,
};
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

static SIGNAL_PIPE: AtomicI32 = AtomicI32::new(-1);
static STOP_FLAG: AtomicI32 = AtomicI32::new(0);

struct TerminalRestorer {
    original_mode: Arc<Mutex<Option<Termios>>>,
}

impl Drop for TerminalRestorer {
    fn drop(&mut self) {
        let mut orig = self.original_mode.lock().unwrap();
        if let Some(old) = orig.take() {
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

extern "C" fn handle_stop(_: i32) {
    STOP_FLAG.store(1, Ordering::SeqCst);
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut stream = connect_to_daemon().expect("Failed to connect to or start daemon");

    let is_tty = unsafe { isatty(0) } != 0;

    let mut pipefds = [0i32; 2];
    unsafe { pipe(pipefds.as_mut_ptr()) };
    SIGNAL_PIPE.store(pipefds[1], Ordering::SeqCst);

    let mut sa: SigAction = unsafe { std::mem::zeroed() };
    sa.sa_handler = Some(handle_sigwinch);
    unsafe { sigaction(SIGWINCH, &sa, std::ptr::null_mut()) };

    let mut sa_stop: SigAction = unsafe { std::mem::zeroed() };
    sa_stop.sa_handler = Some(handle_stop);
    unsafe {
        sigaction(2, &sa_stop, std::ptr::null_mut()); // SIGINT
        sigaction(15, &sa_stop, std::ptr::null_mut()); // SIGTERM
    }

    // Send initial size if TTY
    if is_tty {
        if let Ok(size) = get_terminal_size(0) {
            let msg = format!("WINCH {} {} {} {}", size.rows, size.cols, size.xpixel, size.ypixel);
            let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, msg.into_bytes()));
        }
    }

    // Send invocation: INVOKE\0cwd\0argc(4)argv0\0...envc(4)key=val\0...
    let cwd = std::env::current_dir().unwrap_or_default().to_string_lossy().to_string();
    let mut invoke_payload = b"INVOKE\0".to_vec();
    invoke_payload.extend_from_slice(cwd.as_bytes());
    invoke_payload.push(0);
    
    let argc = (args.len() - 1) as u32;
    invoke_payload.extend_from_slice(&argc.to_le_bytes());
    for arg in &args[1..] {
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
    let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, invoke_payload));

    let original_mode = Arc::new(Mutex::new(None::<Termios>));
    let _restorer = TerminalRestorer { original_mode: Arc::clone(&original_mode) };
    let original_mode_clone = Arc::clone(&original_mode);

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

    let mut buf = [0u8; 4096];
    loop {
        if STOP_FLAG.load(Ordering::SeqCst) != 0 {
            break;
        }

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
                    if frame.kind == FRAME_KIND_CONTROL {
                        let msg = String::from_utf8_lossy(&frame.payload);
                        if msg == "RAW_MODE ON" {
                            let mut termios = unsafe { std::mem::zeroed() };
                            if unsafe { tcgetattr(0, &mut termios) } == 0 {
                                let mut orig = original_mode_clone.lock().unwrap();
                                if orig.is_none() {
                                    *orig = Some(termios.clone());
                                }
                                termios.c_iflag &= !(IGNBRK | BRKINT | PARMRK | ISTRIP | INLCR | IGNCR | ICRNL | IXON);
                                termios.c_oflag &= !OPOST;
                                termios.c_lflag &= !(ECHO | ECHONL | ICANON | ISIG | IEXTEN);
                                termios.c_cflag &= !(CSIZE | PARENB);
                                termios.c_cflag |= CS8;
                                termios.c_cc[VMIN] = 1;
                                termios.c_cc[VTIME] = 0;
                                unsafe { tcsetattr(0, TCSANOW, &termios) };
                            }
                        } else if msg == "RAW_MODE OFF" {
                            let mut orig = original_mode_clone.lock().unwrap();
                            if let Some(old) = orig.take() {
                                unsafe { tcsetattr(0, TCSANOW, &old) };
                            }
                        } else if msg.starts_with("EXIT_STATUS ") {
                            let code: i32 = msg[12..].parse().unwrap_or(0);
                            std::process::exit(code);
                        }
                    } else {
                        let _ = std::io::stdout().write_all(&frame.payload);
                        let _ = std::io::stdout().flush();
                    }
                }
                Err(_) => break, // EOF or error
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

        if poll_fds[0].revents & POLLIN != 0 {
            match std::io::stdin().read(&mut buf) {
                Ok(0) => {
                    // Send EOF to session? For now just keep going?
                    // Actually, if stdin is closed, we might want to tell the session.
                    // But for now let's just stop polling stdin.
                    poll_fds[0].fd = -1;
                }
                Ok(n) => {
                    let _ = write_frame(&mut stream, &Frame::new(FRAME_KIND_DATA, buf[..n].to_vec()));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    }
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
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not find own executable: {}", e))?;
    let bin_dir = current_exe.parent().ok_or("Could not find binary directory")?;
    let batd_path = bin_dir.join("batd");
    let session_path = bin_dir.join("bat-session");

    if !batd_path.exists() {
        return Err(format!("Daemon binary not found at {:?}", batd_path));
    }

    std::process::Command::new(batd_path)
        .arg(session_path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn daemon: {}", e))?;

    Ok(())
}
