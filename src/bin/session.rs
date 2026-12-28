use bat::{
    read_frame, write_frame, Frame, TerminalSize, FRAME_KIND_CONTROL, FRAME_KIND_DATA,
    FRAME_KIND_STDERR, posix_openpt, grantpt, unlockpt, ptsname, O_RDWR, O_NOCTTY, TIOCSCTTY,
    set_terminal_size, is_debug_enabled,
};
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn setsid() -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
}

type Output = Arc<Mutex<io::Stdout>>;
type Completion = mpsc::Receiver<Result<(), String>>;

/// Which of the client's streams are a terminal.
#[derive(Clone, Copy)]
struct Streams {
    terminal: bool,
    stderr_terminal: bool,
}

/// What the frame loop needs to reach a running command.
struct Running {
    pgid: i32,
    terminal: Option<File>,
    input: Option<mpsc::Sender<Vec<u8>>>,
}

struct Invocation {
    cwd: String,
    argv: Vec<String>,
    env: Vec<String>,
}

fn main() {
    let debug = is_debug_enabled();
    if debug {
        eprintln!("[DEBUG] Session started, PID={}", std::process::id());
    }
    println!("SESSION_READY");
    let mut stdin = io::stdin();
    let out: Output = Arc::new(Mutex::new(io::stdout()));
    let mut size: Option<TerminalSize> = None;
    let mut streams = Streams { terminal: true, stderr_terminal: true };
    let mut running: Option<Running> = None;

    while let Ok(frame) = read_frame(&mut stdin) {
        if debug {
            eprintln!("[DEBUG] Recv frame: kind={}, size={}", frame.kind, frame.payload.len());
        }
        if frame.kind == FRAME_KIND_DATA {
            if let Some(input) = running.as_ref().and_then(|running| running.input.as_ref()) {
                let _ = input.send(frame.payload);
            }
            continue;
        }
        if frame.kind != FRAME_KIND_CONTROL {
            continue;
        }
        let msg = String::from_utf8_lossy(&frame.payload);
        if msg == "GET_PID" {
            send(&out, FRAME_KIND_CONTROL, format!("PID={}", std::process::id()).into_bytes());
        } else if let Some((key, value)) = msg.strip_prefix("SET_ENV ").and_then(|v| v.split_once('=')) {
            std::env::set_var(key, value);
            send(&out, FRAME_KIND_CONTROL, b"OK".to_vec());
        } else if let Some(key) = msg.strip_prefix("GET_ENV ") {
            let value = std::env::var(key).unwrap_or_else(|_| "NOT_SET".to_string());
            send(&out, FRAME_KIND_CONTROL, value.into_bytes());
        } else if let Some(values) = msg.strip_prefix("WINCH ") {
            let values: Vec<u16> = values.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            if let [rows, cols, xpixel, ypixel] = values[..] {
                let new_size = TerminalSize { rows, cols, xpixel, ypixel };
                size = Some(new_size);
                if let Some(terminal) = running.as_ref().and_then(|running| running.terminal.as_ref()) {
                    let _ = set_terminal_size(terminal.as_raw_fd(), &new_size);
                }
            }
        } else if let Some(values) = msg.strip_prefix("STREAMS ") {
            streams = Streams {
                terminal: values.starts_with('1'),
                stderr_terminal: values.ends_with('1'),
            };
        } else if msg == "STDIN_EOF" {
            if let Some(running) = running.as_mut() {
                running.input = None;
            }
        } else if msg.starts_with("INVOKE") {
            let Some(invocation) = parse_invocation(&frame.payload) else {
                break;
            };
            match start(invocation, streams, size, &out) {
                Ok(started) => running = Some(started),
                Err(error) => send(&out, FRAME_KIND_CONTROL, format!("ERROR {}", error).into_bytes()),
            }
        } else if msg == "EXIT" {
            break;
        }
    }

    if let Some(running) = running {
        cleanup_process_group(running.pgid);
    }
}

fn send(out: &Output, kind: u8, payload: Vec<u8>) {
    let mut out = out.lock().unwrap();
    if let Err(error) = write_frame(&mut *out, &Frame::new(kind, payload)) {
        eprintln!("Failed to send to the client: {}", error);
    }
}

/// Parses `INVOKE\0cwd\0argc(4)argv\0...envc(4)key=value\0...`.
fn parse_invocation(payload: &[u8]) -> Option<Invocation> {
    fn string(rest: &mut &[u8]) -> Option<String> {
        let end = rest.iter().position(|&byte| byte == 0)?;
        let value = String::from_utf8_lossy(&rest[..end]).into_owned();
        *rest = &rest[end + 1..];
        Some(value)
    }
    fn strings(rest: &mut &[u8]) -> Option<Vec<String>> {
        let count = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?);
        *rest = &rest[4..];
        (0..count).map(|_| string(rest)).collect()
    }
    let mut rest = payload;
    string(&mut rest)?;
    Some(Invocation {
        cwd: string(&mut rest)?,
        argv: strings(&mut rest)?,
        env: strings(&mut rest)?,
    })
}

fn start(
    invocation: Invocation,
    streams: Streams,
    size: Option<TerminalSize>,
    out: &Output,
) -> Result<Running, String> {
    let Invocation { cwd, mut argv, env } = invocation;
    eprintln!("SESSION_INVOKE cwd='{}' argv={:?} env_count={}", cwd, argv, env.len());
    if !cwd.is_empty() {
        let _ = std::env::set_current_dir(&cwd);
    }
    for var in env {
        if let Some((key, value)) = var.split_once('=') {
            std::env::set_var(key, value);
        }
    }
    // Without a terminal a plain `sh` reads its commands from standard input.
    if argv.is_empty() && streams.terminal {
        argv = vec!["sh".to_string(), "-i".to_string()];
    }

    let mut command = shell_command(&argv, streams.terminal);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut master = None;
    if streams.terminal {
        let (terminal, slave) = open_terminal(size)?;
        let share = || slave.try_clone().map_err(|e| format!("Failed to share terminal: {}", e));
        command.stdin(share()?).stdout(share()?);
        if streams.stderr_terminal {
            command.stderr(share()?);
        }
        master = Some(terminal);
    }
    let controlling_terminal = streams.terminal;
    unsafe {
        command.pre_exec(move || {
            setsid();
            if controlling_terminal {
                // Standard input is the terminal at this point.
                ioctl(0, TIOCSCTTY, 0);
            }
            Ok(())
        });
    }
    let child = command.spawn();
    attach(command, child, master, out)
}

/// Connects the streams of a spawned command to the client.
fn attach(
    command: Command,
    child: io::Result<Child>,
    master: Option<File>,
    out: &Output,
) -> Result<Running, String> {
    // Close our copies of the slave so the master reports the end when the command exits.
    drop(command);
    let mut child = child.map_err(|e| format!("Failed to spawn shell: {}", e))?;

    let mut outputs = Vec::new();
    let input: Box<dyn Write + Send> = match &master {
        Some(master) => {
            let share = || master.try_clone().map_err(|e| format!("Failed to share terminal: {}", e));
            outputs.push(forward(share()?, FRAME_KIND_DATA, out));
            Box::new(share()?)
        }
        None => {
            let stdout = child.stdout.take().ok_or("Missing output pipe")?;
            outputs.push(forward(File::from(OwnedFd::from(stdout)), FRAME_KIND_DATA, out));
            Box::new(child.stdin.take().ok_or("Missing input pipe")?)
        }
    };
    if let Some(stderr) = child.stderr.take() {
        outputs.push(forward(File::from(OwnedFd::from(stderr)), FRAME_KIND_STDERR, out));
    }

    let running = Running {
        pgid: child.id() as i32,
        terminal: master,
        input: Some(write_input(input, out)),
    };
    let out = Arc::clone(out);
    thread::spawn(move || {
        report_completion(child, outputs, &out);
        std::process::exit(0);
    });
    Ok(running)
}

fn shell_command(argv: &[String], terminal: bool) -> Command {
    let mut command = Command::new("sh");
    let Some(first) = argv.first() else {
        return command;
    };
    let rest = &argv[1..];
    match first.as_str() {
        option @ ("-c" | "-k") => {
            let (script, parameters) = match rest.split_first() {
                Some((script, parameters)) => (script.clone(), parameters),
                None => (String::new(), rest),
            };
            let script = if option == "-k" {
                let shell = if terminal { "sh -i" } else { "sh" };
                format!("{}\nexec {}", script, shell)
            } else {
                script
            };
            // $0 is `sh`, the parameters follow.
            command.arg("-c").arg(script).arg("sh").args(parameters);
        }
        _ => {
            // Passing the words as parameters keeps words such as `--help` from being
            // read as options of `sh`.
            command.arg("-c").arg("exec \"$@\"").arg("sh").args(argv);
        }
    }
    command
}

fn open_terminal(size: Option<TerminalSize>) -> Result<(File, File), String> {
    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    if master_fd < 0 {
        return Err("posix_openpt failed".to_string());
    }
    let master = unsafe { File::from_raw_fd(master_fd) };
    if unsafe { grantpt(master_fd) } != 0 || unsafe { unlockpt(master_fd) } != 0 {
        return Err(format!("Failed to unlock terminal: {}", io::Error::last_os_error()));
    }
    let name = unsafe { ptsname(master_fd) };
    if name.is_null() {
        return Err("ptsname failed".to_string());
    }
    let name = unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned();
    if let Some(size) = size {
        let _ = set_terminal_size(master_fd, &size);
    }
    let slave = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&name)
        .map_err(|e| format!("Failed to open slave {}: {}", name, e))?;
    Ok((master, slave))
}

fn forward(mut source: File, kind: u8, out: &Output) -> Completion {
    let out = Arc::clone(out);
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut buf = [0u8; 32 * 1024];
        let result = loop {
            match source.read(&mut buf) {
                Ok(0) => break Ok(()),
                Ok(n) => {
                    let mut out = out.lock().unwrap();
                    if let Err(error) = write_frame(&mut *out, &Frame::new(kind, buf[..n].to_vec())) {
                        break Err(format!("Failed to forward output: {}", error));
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                // A terminal master reports EIO once the last slave is closed.
                Err(error) if error.raw_os_error() == Some(5) => break Ok(()),
                Err(error) => break Err(format!("Failed to read output: {}", error)),
            }
        };
        let _ = done_tx.send(result);
    });
    done_rx
}

/// Writes input on its own thread, so that a command that does not read cannot stop
/// the frame loop. Every written block is acknowledged, which bounds the queue.
fn write_input(mut sink: Box<dyn Write + Send>, out: &Output) -> mpsc::Sender<Vec<u8>> {
    let out = Arc::clone(out);
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    thread::spawn(move || {
        for block in rx {
            // A command may close its input early; the rest is discarded.
            let _ = sink.write_all(&block);
            send(&out, FRAME_KIND_CONTROL, b"STDIN_ACK".to_vec());
        }
    });
    tx
}

fn cleanup_process_group(pgid: i32) {
    unsafe {
        kill(-pgid, 15);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
    while std::time::Instant::now() < deadline {
        if unsafe { kill(-pgid, 0) } != 0 {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    unsafe {
        kill(-pgid, 9);
    }
}

fn report_completion(mut child: Child, outputs: Vec<Completion>, out: &Output) {
    let outcome = child
        .wait()
        .map_err(|e| format!("Failed to wait for command: {}", e))
        .and_then(|status| {
            for output in outputs {
                output.recv().map_err(|e| format!("Failed to drain command output: {}", e))??;
            }
            status
                .code()
                .or_else(|| status.signal().map(|signal| 128 + signal))
                .ok_or_else(|| "Command terminated without an exit code".to_string())
        });
    let msg = match outcome {
        Ok(status) => format!("EXIT_STATUS {}", status),
        Err(error) => format!("ERROR {}", error),
    };
    send(out, FRAME_KIND_CONTROL, msg.into_bytes());
}
