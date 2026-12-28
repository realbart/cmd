use bat::{
    get_endpoint_path_in, read_frame, write_frame, Frame, FRAME_KIND_CONTROL, FRAME_KIND_DATA,
};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

struct OwnedProcess(Child);

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        match self.0.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => {
                if let Err(error) = self.0.kill() {
                    eprintln!("Failed to stop process {}: {error}", self.0.id());
                }
            }
            Err(error) => {
                eprintln!("Failed to inspect process {}: {error}", self.0.id());
                return;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if !matches!(self.0.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        eprintln!("Process {} did not exit after cleanup", self.0.id());
    }
}

struct RuntimeDir(PathBuf);

impl RuntimeDir {
    fn new() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bat-output-{}-{unique}", std::process::id()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .expect("create runtime directory");
        Self(path)
    }
}

impl Drop for RuntimeDir {
    fn drop(&mut self) {
        let socket = get_endpoint_path_in(&self.0);
        if socket.exists() {
            if let Err(error) = fs::remove_file(&socket) {
                eprintln!("Failed to remove {}: {error}", socket.display());
            }
        }
        for name in ["batd.log", "batd.lock"] {
            let file = self.0.join(name);
            if file.exists() {
                if let Err(error) = fs::remove_file(&file) {
                    eprintln!("Failed to remove {}: {error}", file.display());
                }
            }
        }
        if let Err(error) = fs::remove_dir(&self.0) {
            eprintln!("Failed to remove {}: {error}", self.0.display());
        }
    }
}

fn run_client(runtime: &Path, args: &[&str]) -> (i32, Vec<u8>, String) {
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(args)
        .env("BAT_RUNTIME_DIR", runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let stdout = client.0.stdout.take().unwrap();
    let stderr = client.0.stderr.take().unwrap();
    let (stdout_tx, stdout_rx) = mpsc::channel();
    let (stderr_tx, stderr_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = BufReader::new(stdout)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = stdout_tx.send(result);
    });
    thread::spawn(move || {
        let mut text = String::new();
        let result = BufReader::new(stderr)
            .read_to_string(&mut text)
            .map(|_| text);
        let _ = stderr_tx.send(result);
    });
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(status) = client.0.try_wait().expect("check client status") {
            break status.code().expect("client terminated by signal");
        }
        assert!(Instant::now() < deadline, "client timed out");
        thread::sleep(Duration::from_millis(10));
    };
    let stdout = stdout_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("stdout timeout")
        .unwrap();
    let stderr = stderr_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("stderr timeout")
        .unwrap();
    (status, stdout, stderr)
}

fn run_command(command: &str) -> (Vec<u8>, i32) {
    let child = Command::new(env!("CARGO_BIN_EXE_bat-session"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start session");
    let mut session = OwnedProcess(child);
    let stdout = session.0.stdout.take().expect("session stdout");
    let mut stdin = session.0.stdin.take().expect("session stdin");
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let result = (|| {
            let mut reader = BufReader::new(stdout);
            let mut ready = String::new();
            reader.read_line(&mut ready).map_err(|e| e.to_string())?;
            if ready != "SESSION_READY\n" {
                return Err(format!("unexpected readiness: {ready:?}"));
            }
            let mut output = Vec::new();
            loop {
                let frame = read_frame(&mut reader)?;
                if frame.kind == FRAME_KIND_DATA {
                    output.extend_from_slice(&frame.payload);
                } else if frame.kind == FRAME_KIND_CONTROL {
                    let message = String::from_utf8(frame.payload).map_err(|e| e.to_string())?;
                    if let Some(status) = message.strip_prefix("EXIT_STATUS ") {
                        let status = status.parse::<i32>().map_err(|e| e.to_string())?;
                        return Ok((output, status));
                    }
                    return Err(format!("unexpected control frame: {message}"));
                }
            }
        })();
        let _ = tx.send(result);
    });

    let cwd = std::env::current_dir().expect("current directory");
    let mut invocation = b"INVOKE\0".to_vec();
    invocation.extend_from_slice(cwd.to_str().expect("UTF-8 directory").as_bytes());
    invocation.push(0);
    invocation.extend_from_slice(&2_u32.to_le_bytes());
    invocation.extend_from_slice(b"-c\0");
    invocation.extend_from_slice(command.as_bytes());
    invocation.push(0);
    invocation.extend_from_slice(&0_u32.to_le_bytes());
    write_frame(&mut stdin, &Frame::new(FRAME_KIND_CONTROL, invocation)).expect("send invocation");

    rx.recv_timeout(Duration::from_secs(15))
        .expect("session command timed out")
        .expect("session command failed")
}

#[test]
fn client_receives_output_before_exit() {
    let runtime = RuntimeDir::new();
    let child = Command::new(env!("CARGO_BIN_EXE_batd"))
        .arg(env!("CARGO_BIN_EXE_bat-session"))
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start daemon");
    let mut daemon = OwnedProcess(child);
    let stdout = daemon.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5))
            .expect("daemon readiness timeout")
            .unwrap(),
        "BATD_READY\n"
    );

    let (status, stdout, stderr) = run_client(&runtime.0, &["-c", "printf client-output; exit 7"]);
    assert_eq!(status, 7, "{stderr}");
    assert_eq!(stdout, b"client-output");

    let (status, stdout, stderr) =
        run_client(&runtime.0, &["-c", "head -c 1048576 /dev/zero; exit 9"]);
    assert_eq!(status, 9, "{stderr}");
    assert_eq!(stdout.len(), 1048576);
    assert!(stdout.iter().all(|byte| *byte == 0));
}

#[test]
fn client_reports_session_errors() {
    let runtime = RuntimeDir::new();
    let listener = UnixListener::bind(get_endpoint_path_in(&runtime.0)).expect("bind endpoint");
    listener.set_nonblocking(true).unwrap();
    let (tx, rx) = mpsc::channel();
    let client_path = runtime.0.clone();
    thread::spawn(move || {
        let result = run_client(&client_path, &[]);
        let _ = tx.send(result);
    });

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < deadline, "client connection timed out");
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("accept client: {error}"),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let invocation = read_frame(&mut stream).expect("read invocation");
    assert_eq!(invocation.kind, FRAME_KIND_CONTROL);
    write_frame(
        &mut stream,
        &Frame::new(
            FRAME_KIND_CONTROL,
            b"ERROR simulated drain failure".to_vec(),
        ),
    )
    .expect("send error");
    let (status, _, stderr) = rx
        .recv_timeout(Duration::from_secs(15))
        .expect("client error timed out");
    assert_eq!(status, 1);
    assert!(stderr.contains("simulated drain failure"), "{stderr}");
}

fn start_daemon(runtime: &Path, session: &Path) -> OwnedProcess {
    let child = Command::new(env!("CARGO_BIN_EXE_batd"))
        .arg(session)
        .env("BAT_RUNTIME_DIR", runtime)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start daemon");
    let mut daemon = OwnedProcess(child);
    let stdout = daemon.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5))
            .expect("daemon readiness timeout")
            .unwrap(),
        "BATD_READY\n"
    );
    daemon
}

/// Runs `bat` with redirected streams, feeding `input` to its standard input.
fn run_piped(runtime: &Path, args: &[&str], input: Vec<u8>) -> (i32, Vec<u8>, String) {
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(args)
        .env("BAT_RUNTIME_DIR", runtime)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let mut stdin = client.0.stdin.take().unwrap();
    // The command may exit without reading everything.
    thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let mut stdout = client.0.stdout.take().unwrap();
    let mut stderr = client.0.stderr.take().unwrap();
    let (stdout_tx, stdout_rx) = mpsc::channel();
    let (stderr_tx, stderr_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stdout_tx.send(stdout.read_to_end(&mut bytes).map(|_| bytes));
    });
    thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr_tx.send(stderr.read_to_string(&mut text).map(|_| text));
    });
    let status = wait_for_exit(&mut client).code().expect("client ended by signal");
    let stdout = stdout_rx.recv_timeout(Duration::from_secs(5)).expect("stdout").unwrap();
    let stderr = stderr_rx.recv_timeout(Duration::from_secs(5)).expect("stderr").unwrap();
    (status, stdout, stderr)
}

#[test]
fn redirected_streams_pass_through_unchanged() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let binary: Vec<u8> = (0..=255u8).cycle().take(4 * 1024 * 1024).collect();

    // Input and output at the same time, larger than any buffer on the way.
    let (status, stdout, stderr) = run_piped(&runtime.0, &["-c", "cat"], binary.clone());
    assert_eq!(status, 0, "{stderr}");
    assert!(stdout == binary, "got {} bytes", stdout.len());

    let (status, stdout, stderr) =
        run_piped(&runtime.0, &["-c", "echo out; echo err >&2"], Vec::new());
    assert_eq!((status, stdout.as_slice(), stderr.as_str()), (0, b"out\n".as_slice(), "err\n"));

    // Without a command the shell reads its commands from standard input.
    let (status, stdout, stderr) =
        run_piped(&runtime.0, &[], b"echo from-stdin\nexit 3\n".to_vec());
    assert_eq!((status, stdout.as_slice()), (3, b"from-stdin\n".as_slice()), "{stderr}");

    let (status, _, stderr) = run_piped(&runtime.0, &["-c", "exit 5"], binary);
    assert_eq!(status, 5, "{stderr}");
}

#[test]
fn redirected_stderr_stays_off_the_terminal() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut master, slave) = open_pty();
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "echo ERR-$((1+1)) >&2; echo OUT-$((1+1))"])
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdin(slave.try_clone().unwrap())
        .stdout(slave.try_clone().unwrap())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let mut output = Vec::new();
    read_until(&mut master, &mut output, b"OUT-2");
    assert_eq!(wait_for_exit(&mut client).code(), Some(0));
    let mut errors = String::new();
    client.0.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
    assert_eq!(errors, "ERR-2\n");
    assert!(!String::from_utf8_lossy(&output).contains("ERR-2"));
}

#[test]
fn closed_output_pipe_ends_the_command() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut client, command) = start_long_command_with(&runtime.0, "echo $$; exec yes");

    // start_long_command_with has dropped the reading end.
    assert_eq!(wait_for_exit(&mut client).code(), Some(141));
    wait_for_process_end(command);
}

#[test]
fn signals_are_reported_as_128_plus_their_number() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));

    // The command is ended by a signal.
    for (script, expected) in [("kill -TERM $$", 143), ("kill -KILL $$", 137)] {
        let (status, _, stderr) = run_client(&runtime.0, &["-c", script]);
        assert_eq!((status, stderr.as_str()), (expected, ""), "{script}");
    }

    // `bat` itself is ended by a signal.
    for (signal, expected) in [(1, 129), (2, 130), (15, 143)] {
        let (mut client, command) = start_long_command(&runtime.0);
        assert_eq!(unsafe { kill(client.0.id() as i32, signal) }, 0);
        assert_eq!(wait_for_exit(&mut client).code(), Some(expected));
        wait_for_process_end(command);
    }
}

#[test]
fn help_explains_every_form_without_starting_a_daemon() {
    let runtime = RuntimeDir::new();
    for args in [&["--help"][..], &["-h"], &["--idle-timeout", "5", "--help"]] {
        let (status, stdout, stderr) = run_client(&runtime.0, args);
        let text = String::from_utf8(stdout).unwrap();
        assert_eq!(status, 0, "{args:?}: {stderr}");
        for form in ["-c ", "-k ", "--idle-timeout", "--help", "--version"] {
            assert!(text.contains(form), "{args:?} does not explain {form:?}: {text}");
        }
    }
    assert!(!get_endpoint_path_in(&runtime.0).exists(), "help started a daemon");
}

#[test]
fn command_forms_run_the_command_and_exit_or_stay() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));

    // `bat` has Unix-style options only: these are paths, not options.
    for word in ["/c", "/k", "/?", "-C"] {
        let (status, stdout, _) = run_piped(&runtime.0, &[word, "echo ran"], Vec::new());
        assert_eq!((status, stdout.as_slice()), (127, b"".as_slice()), "{word}");
    }

    // -k runs the command and then continues in the same shell.
    let input = b"echo $X $PWD\nexit 4\n".to_vec();
    let (status, stdout, stderr) = run_piped(&runtime.0, &["-k", "cd /tmp; export X=kept"], input);
    assert_eq!((status, stdout.as_slice()), (4, b"kept /tmp\n".as_slice()), "{stderr}");

    let (mut master, slave) = open_pty();
    let mut client = start_on_terminal(&runtime.0, &slave, &["-k", "echo FIRST-$((1+1))"]);
    let mut output = Vec::new();
    read_until(&mut master, &mut output, b"FIRST-2");
    master.write_all(b"exit 6\r").unwrap();
    assert_eq!(wait_for_exit(&mut client).code(), Some(6));
}

#[test]
fn invocation_keeps_arguments_directory_and_environment() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let output = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "pwd; echo \"$FORWARDED\"; printf '<%s>' \"$@\""])
        .args(["arg with space", "", "*", "--help"])
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .env("FORWARDED", "from the client")
        .current_dir(&runtime.0)
        .stdin(Stdio::null())
        .output()
        .expect("run client");
    let expected = format!(
        "{}\nfrom the client\n<arg with space><><*><--help>",
        fs::canonicalize(&runtime.0).unwrap().display()
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn sessions_have_their_own_environment() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let connect = || UnixStream::connect(get_endpoint_path_in(&runtime.0)).expect("connect");
    let request = |stream: &mut UnixStream, message: &str| {
        let frame = Frame::new(FRAME_KIND_CONTROL, message.as_bytes().to_vec());
        write_frame(stream, &frame).unwrap();
        String::from_utf8(read_frame(stream).unwrap().payload).unwrap()
    };

    let (mut first, mut second) = (connect(), connect());
    assert_eq!(request(&mut first, "SET_ENV VAR=one"), "OK");
    assert_eq!(request(&mut second, "SET_ENV VAR=two"), "OK");
    assert_eq!(request(&mut first, "GET_ENV VAR"), "one");
    assert_eq!(request(&mut second, "GET_ENV VAR"), "two");
}

#[test]
fn keys_mouse_and_unicode_reach_the_command_unchanged() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut master, slave) = open_pty();
    // Ctrl+C, Ctrl+Z, Tab, Enter, arrow up, F5, a mouse click and non-ASCII text.
    let input = "\x03\x1a\t\r\x1b[A\x1b[15~\x1b[<0;10;5Mé€😀".as_bytes();
    let script = format!(
        "stty raw -echo; printf 'READ''Y'; dd bs=1 count={} 2>/dev/null | od -An -v -tx1 | tr -d ' \\n'; printf 'EN''D'",
        input.len()
    );
    let mut client = start_on_terminal(&runtime.0, &slave, &["-c", &script]);
    let mut output = Vec::new();
    read_until(&mut master, &mut output, b"READY");
    master.write_all(input).unwrap();
    read_until(&mut master, &mut output, b"END");

    let hex: String = input.iter().map(|byte| format!("{byte:02x}")).collect();
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains(&format!("{hex}END")), "{text:?}");
    assert_eq!(wait_for_exit(&mut client).code(), Some(0));
}

#[test]
fn terminal_size_and_interrupt_key_reach_the_command() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut master, slave) = open_pty();
    let resize = |master: &fs::File, rows, cols| {
        let size = bat::TerminalSize { rows, cols, xpixel: 0, ypixel: 0 };
        bat::set_terminal_size(master.as_raw_fd(), &size).expect("resize");
    };
    resize(&master, 24, 80);
    let script = "trap 'stty size' WINCH; stty size; while :; do sleep 0.1; done";
    let mut client = start_on_terminal(&runtime.0, &slave, &["-c", script]);
    let mut output = Vec::new();
    read_until(&mut master, &mut output, b"24 80");

    resize(&master, 30, 100);
    // The test's PTY is not the client's controlling terminal, so signal it here.
    assert_eq!(unsafe { kill(client.0.id() as i32, bat::SIGWINCH) }, 0);
    read_until(&mut master, &mut output, b"30 100");

    master.write_all(b"\x03").unwrap();
    assert_eq!(wait_for_exit(&mut client).code(), Some(130));
}

#[test]
fn disconnect_with_unread_input_leaves_no_command_behind() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "echo $$; exec sleep 30"])
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdin(fs::File::open("/dev/zero").unwrap())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let mut line = String::new();
    BufReader::new(client.0.stdout.take().unwrap())
        .read_line(&mut line)
        .expect("command PID");
    let command = line.trim().parse().expect("command PID");
    thread::sleep(Duration::from_millis(500));

    client.0.kill().expect("kill client");
    wait_for_process_end(command);
}

/// Starts `bat` running a long command and returns it with the command's PID.
fn start_long_command(runtime: &Path) -> (OwnedProcess, u32) {
    start_long_command_with(runtime, "echo $$; exec sleep 30")
}

/// Like `start_long_command`; the command must print its PID first.
fn start_long_command_with(runtime: &Path, script: &str) -> (OwnedProcess, u32) {
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", script])
        .env("BAT_RUNTIME_DIR", runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let mut reader = BufReader::new(client.0.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = reader.read_line(&mut line).map(|_| line);
        let _ = tx.send((result, reader));
    });
    let (line, _) = rx.recv_timeout(Duration::from_secs(5)).expect("no PID");
    let pid = line.unwrap().trim().parse().expect("command PID");
    (client, pid)
}

fn wait_for_process_end(pid: u32) {
    let deadline = Instant::now() + Duration::from_secs(10);
    // A zombie has ended; it only awaits reaping by whoever adopted it.
    while fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|stat| !stat.contains(") Z "))
    {
        assert!(Instant::now() < deadline, "command {pid} was not cleaned up");
        thread::sleep(Duration::from_millis(10));
    }
}

fn assert_connection_lost(client: &mut OwnedProcess) {
    assert_eq!(wait_for_exit(client).code(), Some(1));
    let mut stderr = String::new();
    client
        .0
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    assert!(stderr.contains("connection to the session was lost"), "{stderr}");
}

#[test]
fn client_reports_a_session_that_ends_unexpectedly() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));

    let (status, _, stderr) = run_client(&runtime.0, &["-c", "kill -9 $PPID; sleep 30"]);
    assert_eq!(status, 1, "{stderr}");
    assert!(stderr.contains("connection to the session was lost"), "{stderr}");

    // The daemon keeps serving new sessions.
    let (status, stdout, stderr) = run_client(&runtime.0, &["-c", "printf again"]);
    assert_eq!((status, stdout.as_slice()), (0, b"again".as_slice()), "{stderr}");
}

#[test]
fn client_reports_a_daemon_that_ends_unexpectedly() {
    let runtime = RuntimeDir::new();
    let mut daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut client, command) = start_long_command(&runtime.0);

    daemon.0.kill().expect("kill daemon");
    assert_connection_lost(&mut client);
    wait_for_process_end(command);
}

#[test]
fn disconnected_client_leaves_no_command_behind() {
    let runtime = RuntimeDir::new();
    let _daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut client, command) = start_long_command(&runtime.0);

    client.0.kill().expect("kill client");
    wait_for_process_end(command);
}

#[test]
fn client_reports_a_session_that_cannot_start() {
    let runtime = RuntimeDir::new();
    // The second binary exits without ever reporting readiness.
    for session in [runtime.0.join("no-such-session"), PathBuf::from("/bin/true")] {
        let _daemon = start_daemon(&runtime.0, &session);
        let (status, _, stderr) = run_client(&runtime.0, &["-c", "printf unreachable"]);
        assert_eq!(status, 1, "{stderr}");
        assert!(stderr.contains("Failed to start session"), "{stderr}");
        fs::remove_file(get_endpoint_path_in(&runtime.0)).expect("remove endpoint");
    }
}

fn open_pty() -> (fs::File, fs::File) {
    let fd = unsafe { bat::posix_openpt(bat::O_RDWR | bat::O_NOCTTY | bat::O_NONBLOCK) };
    assert!(fd >= 0, "open PTY: {}", std::io::Error::last_os_error());
    let master = unsafe { fs::File::from_raw_fd(fd) };
    assert_eq!(unsafe { bat::grantpt(fd) }, 0, "grant PTY");
    assert_eq!(unsafe { bat::unlockpt(fd) }, 0, "unlock PTY");
    let name = unsafe { bat::ptsname(fd) };
    assert!(!name.is_null(), "get PTY path");
    let slave_path = unsafe { std::ffi::CStr::from_ptr(name) }.to_str().unwrap();
    let slave = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(slave_path)
        .expect("open PTY slave");
    (master, slave)
}

fn start_on_terminal(runtime: &Path, slave: &fs::File, args: &[&str]) -> OwnedProcess {
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(args)
        .env("BAT_RUNTIME_DIR", runtime)
        .stdin(slave.try_clone().unwrap())
        .stdout(slave.try_clone().unwrap())
        .stderr(slave.try_clone().unwrap())
        .spawn()
        .expect("start client");
    OwnedProcess(child)
}

#[test]
fn abrupt_end_reverts_terminal_emulator_modes() {
    let runtime = RuntimeDir::new();
    let mut daemon = start_daemon(&runtime.0, Path::new(env!("CARGO_BIN_EXE_bat-session")));
    let (mut master, slave) = open_pty();

    // Mouse reporting and a hidden cursor stay changed; bracketed paste is undone by
    // the program itself. The first sequence arrives split in two.
    let script = "printf '\\033[?10'; sleep 0.2; printf '00;1006h\\033[?25l'; \
                  printf '\\033[?2004h\\033[?2004l'; printf 'READ''Y'; sleep 30";
    let mut client = start_on_terminal(&runtime.0, &slave, &["-c", script]);
    let mut output = Vec::new();
    read_until(&mut master, &mut output, b"READY");
    output.clear();
    daemon.0.kill().expect("kill daemon");
    assert_eq!(wait_for_exit(&mut client).code(), Some(1));
    read_until(&mut master, &mut output, b"connection to the session was lost");

    let text = String::from_utf8_lossy(&output).into_owned();
    for revert in ["\x1b[?1000l", "\x1b[?1006l", "\x1b[?25h"] {
        assert!(text.contains(revert), "missing {revert:?} in {text:?}");
    }
    for untouched in ["?2004", "?1049", "?1002", "?1003"] {
        assert!(!text.contains(untouched), "unexpected {untouched} in {text:?}");
    }
}

#[test]
fn command_output_precedes_exit_status() {
    for _ in 0..10 {
        let (output, status) = run_command("printf short-output; exit 7");
        assert_eq!(output, b"short-output");
        assert_eq!(status, 7);
    }

    let (output, status) = run_command("head -c 1048576 /dev/zero; exit 9");
    assert_eq!(output.len(), 1048576);
    assert!(output.iter().all(|byte| *byte == 0));
    assert_eq!(status, 9);

    let (output, status) = run_command("trap '' HUP; printf prefix; (sleep 1; printf suffix) &");
    assert_eq!(output, b"prefixsuffix");
    assert_eq!(status, 0);
}

fn terminal_settings(terminal: &fs::File) -> bat::Termios {
    let mut settings: bat::Termios = unsafe { std::mem::zeroed() };
    assert_eq!(
        unsafe { bat::tcgetattr(terminal.as_raw_fd(), &mut settings) },
        0
    );
    settings
}

fn wait_for_raw_mode(terminal: &fs::File) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while terminal_settings(terminal).c_lflag & (bat::ECHO | bat::ICANON | bat::ISIG) != 0 {
        assert!(Instant::now() < deadline, "client did not enable raw mode");
        thread::sleep(Duration::from_millis(10));
    }
}

fn wait_for_exit(client: &mut OwnedProcess) -> std::process::ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = client.0.try_wait().expect("check client status") {
            return status;
        }
        assert!(Instant::now() < deadline, "client did not exit");
        thread::sleep(Duration::from_millis(10));
    }
}

fn read_until(master: &mut fs::File, output: &mut Vec<u8>, needle: &[u8]) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !output.windows(needle.len()).any(|w| w == needle) {
        let mut buf = [0; 4096];
        match master.read(&mut buf) {
            Ok(0) => panic!("terminal closed"),
            Ok(n) => output.extend_from_slice(&buf[..n]),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("read terminal: {error}"),
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {:?}: {:?}",
            String::from_utf8_lossy(needle),
            String::from_utf8_lossy(output)
        );
    }
}

#[test]
fn interactive_bash_exits_and_restores_terminal() {
    let runtime = RuntimeDir::new();
    let child = Command::new(env!("CARGO_BIN_EXE_batd"))
        .arg(env!("CARGO_BIN_EXE_bat-session"))
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start daemon");
    let mut daemon = OwnedProcess(child);
    let stdout = daemon.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5))
            .expect("daemon readiness timeout")
            .unwrap(),
        "BATD_READY\n"
    );

    let fd = unsafe { bat::posix_openpt(bat::O_RDWR | bat::O_NOCTTY | bat::O_NONBLOCK) };
    assert!(fd >= 0, "open PTY: {}", std::io::Error::last_os_error());
    let mut master = unsafe { fs::File::from_raw_fd(fd) };
    assert_eq!(unsafe { bat::grantpt(fd) }, 0, "grant PTY");
    assert_eq!(unsafe { bat::unlockpt(fd) }, 0, "unlock PTY");
    let name = unsafe { bat::ptsname(fd) };
    assert!(!name.is_null(), "get PTY path");
    let slave_path = unsafe { std::ffi::CStr::from_ptr(name) }.to_str().unwrap();
    let slave = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(slave_path)
        .expect("open PTY slave");
    let original = terminal_settings(&slave);

    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdin(slave.try_clone().unwrap())
        .stdout(slave.try_clone().unwrap())
        .stderr(slave.try_clone().unwrap())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    wait_for_raw_mode(&slave);
    master
            .write_all(b"exec bash --noprofile --norc -i\nprintf 'INTERACTIVE_%s:%s\\n' 'OUTPUT' \"${BASH_VERSION:-missing}\"\n")
            .expect("send shell commands");
    let mut output = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !output
        .windows(b"INTERACTIVE_OUTPUT:".len())
        .any(|w| w == b"INTERACTIVE_OUTPUT:")
    {
        let mut buf = [0; 4096];
        match master.read(&mut buf) {
            Ok(0) => panic!("terminal closed before shell output"),
            Ok(n) => output.extend_from_slice(&buf[..n]),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("read terminal: {error}"),
        }
        assert!(
            Instant::now() < deadline,
            "shell output timed out: {:?}",
            String::from_utf8_lossy(&output)
        );
        thread::sleep(Duration::from_millis(10));
    }
    let marker = b"INTERACTIVE_OUTPUT:";
    let version_start = output
        .windows(marker.len())
        .position(|w| w == marker)
        .unwrap()
        + marker.len();
    let deadline = Instant::now() + Duration::from_secs(5);
    while output.len() <= version_start {
        let mut buf = [0; 4096];
        match master.read(&mut buf) {
            Ok(0) => panic!("terminal closed before bash version"),
            Ok(n) => output.extend_from_slice(&buf[..n]),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("read terminal: {error}"),
        }
        assert!(Instant::now() < deadline, "bash version timed out");
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        output[version_start].is_ascii_digit(),
        "bash did not start: {:?}",
        String::from_utf8_lossy(&output)
    );

    // Like pwsh: query the cursor position; the terminal's reply has no newline.
    master
        .write_all(b"printf '\\033[6n'; IFS= read -rs -t 5 -d R reply; printf 'CPR:%s.\\n' \"${reply#*[}\"\n")
        .expect("query cursor");
    read_until(&mut master, &mut output, b"\x1b[6n");
    master.write_all(b"\x1b[27;1R").expect("answer query");
    read_until(&mut master, &mut output, b"CPR:27;1.");

    output.clear();
    master
        .write_all(b"printf 'SLEEP''ING\\n' # TYPED_ONCE\n")
        .expect("type command");
    read_until(&mut master, &mut output, b"SLEEPING\r\n");
    let echoes = String::from_utf8_lossy(&output).matches("TYPED_ONCE").count();
    assert_eq!(echoes, 1, "{:?}", String::from_utf8_lossy(&output));

    // Ctrl+C must interrupt the program in the session, not the client.
    master.write_all(b"sleep 30\n").expect("start sleep");
    read_until(&mut master, &mut output, b"sleep 30");
    thread::sleep(Duration::from_millis(300));
    master.write_all(b"\x03").expect("send Ctrl+C");
    read_until(&mut master, &mut output, b"^C");
    master
        .write_all(b"printf 'STATUS_%s\\n' $?; exit 7\n")
        .expect("exit shell");
    read_until(&mut master, &mut output, b"STATUS_130");
    assert_eq!(wait_for_exit(&mut client).code(), Some(7));
    assert_eq!(
        format!("{original:?}"),
        format!("{:?}", terminal_settings(&slave))
    );

    // SIGHUP, SIGQUIT and SIGTERM must also restore the terminal.
    for signal in [1, 3, 15] {
        let child = Command::new(env!("CARGO_BIN_EXE_bat"))
            .env("BAT_RUNTIME_DIR", &runtime.0)
            .stdin(slave.try_clone().unwrap())
            .stdout(slave.try_clone().unwrap())
            .stderr(slave.try_clone().unwrap())
            .spawn()
            .expect("start client");
        let mut client = OwnedProcess(child);
        wait_for_raw_mode(&slave);
        assert_eq!(unsafe { bat::kill(client.0.id() as i32, signal) }, 0);
        wait_for_exit(&mut client);
        assert_eq!(
            format!("{original:?}"),
            format!("{:?}", terminal_settings(&slave)),
            "signal {signal}"
        );
    }

    // A lost connection restores the terminal before reporting it.
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "printf 'READ''Y\\n'; sleep 1; kill -9 $PPID; sleep 30"])
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdin(slave.try_clone().unwrap())
        .stdout(slave.try_clone().unwrap())
        .stderr(slave.try_clone().unwrap())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    output.clear();
    read_until(&mut master, &mut output, b"READY");
    wait_for_raw_mode(&slave);
    assert_eq!(wait_for_exit(&mut client).code(), Some(1));
    // Output processing is back on, so the newline arrives as CR LF.
    read_until(&mut master, &mut output, b"connection to the session was lost\r\n");
    assert_eq!(
        format!("{original:?}"),
        format!("{:?}", terminal_settings(&slave))
    );

    // With redirected output the terminal is left alone.
    let child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "echo started; sleep 1"])
        .env("BAT_RUNTIME_DIR", &runtime.0)
        .stdin(slave.try_clone().unwrap())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start client");
    let mut client = OwnedProcess(child);
    let mut reader = BufReader::new(client.0.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = reader.read_line(&mut line).map(|_| line);
        let _ = tx.send((result, reader));
    });
    let (line, _reader) = rx.recv_timeout(Duration::from_secs(5)).expect("no output");
    assert!(line.unwrap().starts_with("started"));
    assert_eq!(
        format!("{original:?}"),
        format!("{:?}", terminal_settings(&slave))
    );
    assert_eq!(wait_for_exit(&mut client).code(), Some(0));
}
