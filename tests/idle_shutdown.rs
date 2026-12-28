use bat::{get_endpoint_path_in, read_frame, write_frame, Frame, FRAME_KIND_CONTROL};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct TestDaemon {
    child: Child,
    runtime: PathBuf,
}

impl TestDaemon {
    fn new_runtime() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let runtime =
            std::env::temp_dir().join(format!("bat-idle-{}-{unique}", std::process::id()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&runtime)
            .expect("create runtime");
        runtime
    }

    fn spawn(value: Option<&str>, capture_stderr: bool) -> Self {
        Self::spawn_with_reservation(value, capture_stderr, false)
    }

    fn spawn_with_reservation(value: Option<&str>, capture_stderr: bool, reserve: bool) -> Self {
        let runtime = Self::new_runtime();
        let mut command = Command::new(env!("CARGO_BIN_EXE_batd"));
        command
            .arg(env!("CARGO_BIN_EXE_bat-session"))
            .env("BAT_RUNTIME_DIR", &runtime)
            .env_remove("BAT_IDLE_TIMEOUT_SECS")
            .stdout(Stdio::piped())
            .stderr(if capture_stderr {
                Stdio::piped()
            } else {
                Stdio::null()
            });
        if reserve {
            command.arg("--await-first-client");
        }
        if let Some(value) = value {
            command.env("BAT_IDLE_TIMEOUT_SECS", value);
        }
        let child = command.spawn().expect("start daemon");
        Self { child, runtime }
    }

    fn spawn_client(value: &str, args: &[&str]) -> Self {
        let runtime = Self::new_runtime();
        let child = Command::new(env!("CARGO_BIN_EXE_bat"))
            .args(args)
            .env("BAT_RUNTIME_DIR", &runtime)
            .env("BAT_IDLE_TIMEOUT_SECS", value)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start client");
        Self { child, runtime }
    }

    fn wait_ready(&mut self) {
        let stdout = self.child.stdout.take().unwrap();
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
    }

    fn connect(&self) -> UnixStream {
        let mut stream = UnixStream::connect(get_endpoint_path_in(&self.runtime)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write_frame(
            &mut stream,
            &Frame::new(FRAME_KIND_CONTROL, b"GET_PID".to_vec()),
        )
        .unwrap();
        let response = read_frame(&mut stream).expect("session response");
        assert!(response.payload.starts_with(b"PID="), "{response:?}");
        stream
    }

    fn wait_exit(&mut self) -> ExitStatus {
        let deadline = Instant::now() + Duration::from_secs(7);
        loop {
            if let Some(status) = self.child.try_wait().expect("check daemon") {
                return status;
            }
            assert!(Instant::now() < deadline, "daemon did not exit");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn assert_running(&mut self) {
        assert!(
            self.child.try_wait().unwrap().is_none(),
            "daemon exited unexpectedly"
        );
    }
}

impl Drop for TestDaemon {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            if let Err(error) = self.child.kill() {
                eprintln!("Failed to stop daemon {}: {error}", self.child.id());
            }
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let socket = get_endpoint_path_in(&self.runtime);
        if socket.exists() {
            fs::remove_file(socket).expect("remove test socket");
        }
        for name in ["batd.log", "batd.lock"] {
            let file = self.runtime.join(name);
            if file.exists() {
                fs::remove_file(file).expect("remove test file");
            }
        }
        fs::remove_dir(&self.runtime).expect("remove test runtime");
    }
}

fn run_update(runtime: &std::path::Path, value: &str) -> ExitStatus {
    run_update_with_diagnostic(runtime, value).0
}

fn run_update_with_diagnostic(runtime: &std::path::Path, value: &str) -> (ExitStatus, String) {
    run_client_with_diagnostic(runtime, &["--idle-timeout", value])
}

fn run_client_with_diagnostic(runtime: &std::path::Path, args: &[&str]) -> (ExitStatus, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(args)
        .env("BAT_RUNTIME_DIR", runtime)
        .env("BAT_IDLE_TIMEOUT_SECS", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start update");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().expect("check update") {
            let mut diagnostic = String::new();
            child.stderr.take().unwrap().read_to_string(&mut diagnostic).unwrap();
            return (status, diagnostic);
        }
        if Instant::now() >= deadline {
            child.kill().expect("stop timed-out update");
            child.wait().expect("reap timed-out update");
            panic!("update timed out");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn startup_configuration_rejects_invalid_values() {
    for value in [
        "",
        "-1",
        "+1",
        "1.5",
        "604801",
        " 1",
        "x",
        "18446744073709551616",
    ] {
        let mut daemon = TestDaemon::spawn(Some(value), true);
        assert!(
            !daemon.wait_exit().success(),
            "accepted invalid value {value:?}"
        );
        let mut stderr = String::new();
        daemon
            .child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut stderr)
            .unwrap();
        assert!(
            stderr.contains("BAT_IDLE_TIMEOUT_SECS"),
            "missing diagnostic: {stderr}"
        );
        assert!(!get_endpoint_path_in(&daemon.runtime).exists());
    }
}

#[test]
fn daemon_log_records_failures_and_survives_a_second_start() {
    let runtime = TestDaemon::new_runtime();
    let child = Command::new(env!("CARGO_BIN_EXE_batd"))
        .arg(runtime.join("no-such-session"))
        .env("BAT_RUNTIME_DIR", &runtime)
        .env_remove("BAT_IDLE_TIMEOUT_SECS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start daemon");
    let mut daemon = TestDaemon { child, runtime };
    daemon.wait_ready();

    let mut stream = UnixStream::connect(get_endpoint_path_in(&daemon.runtime)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, b"GET_PID".to_vec())).unwrap();
    let response = read_frame(&mut stream).expect("startup failure report");
    assert!(response.payload.starts_with(b"ERROR "), "{response:?}");
    let log = daemon.runtime.join("batd.log");
    let failure = "Failed to spawn session";
    assert!(fs::read_to_string(&log).unwrap().contains(failure));

    let mut second = Command::new(env!("CARGO_BIN_EXE_batd"))
        .env("BAT_RUNTIME_DIR", &daemon.runtime)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start second daemon");
    let deadline = Instant::now() + Duration::from_secs(5);
    while second.try_wait().expect("check second daemon").is_none() {
        if Instant::now() >= deadline {
            second.kill().expect("stop second daemon");
            second.wait().expect("reap second daemon");
            panic!("second daemon did not exit");
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(fs::read_to_string(&log).unwrap().contains(failure));
}

#[test]
fn daemon_without_argument_uses_the_session_binary_next_to_it() {
    let runtime = TestDaemon::new_runtime();
    let child = Command::new(env!("CARGO_BIN_EXE_batd"))
        .env("BAT_RUNTIME_DIR", &runtime)
        .env_remove("BAT_IDLE_TIMEOUT_SECS")
        .env("PATH", "/nonexistent")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start daemon");
    let mut daemon = TestDaemon { child, runtime };
    daemon.wait_ready();
    daemon.connect();
}

#[test]
fn client_reports_invalid_configuration_before_starting_daemon() {
    let mut client = TestDaemon::spawn_client("invalid", &[]);
    assert!(!client.wait_exit().success());
    let mut stderr = String::new();
    client
        .child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    assert!(stderr.contains("BAT_IDLE_TIMEOUT_SECS"), "{stderr}");
    assert!(!get_endpoint_path_in(&client.runtime).exists());
}

#[test]
fn zero_timeout_allows_the_starting_client_to_run() {
    let mut client = TestDaemon::spawn_client("0", &["-c", "exit 0"]);
    assert!(
        client.wait_exit().success(),
        "client could not start a zero-timeout daemon"
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while get_endpoint_path_in(&client.runtime).exists() {
        assert!(
            Instant::now() < deadline,
            "zero-timeout daemon did not exit"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn zero_timeout_startup_reservation_expires() {
    let started = Instant::now();
    let mut daemon = TestDaemon::spawn_with_reservation(Some("0"), false, true);
    daemon.wait_ready();
    assert!(daemon.wait_exit().success());
    assert!(started.elapsed() >= Duration::from_secs(4));
}

#[test]
fn startup_configuration_accepts_bounds_and_default() {
    let mut zero = TestDaemon::spawn(Some("0"), false);
    zero.wait_ready();
    assert!(zero.wait_exit().success());
    assert!(!get_endpoint_path_in(&zero.runtime).exists());

    let mut maximum = TestDaemon::spawn(Some("604800"), false);
    maximum.wait_ready();
    maximum.assert_running();

    let mut default = TestDaemon::spawn(None, false);
    default.wait_ready();
    thread::sleep(Duration::from_millis(1200));
    default.assert_running();
}

#[test]
fn standalone_idle_timeout_update_does_not_start_session() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();

    let mut client = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["--idle-timeout", "0"])
        .env("BAT_RUNTIME_DIR", &daemon.runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("send standalone idle update");
    let status = client.wait().expect("wait for standalone update");
    assert!(status.success(), "standalone idle update failed");

    assert!(daemon.wait_exit().success());
    assert!(!get_endpoint_path_in(&daemon.runtime).exists());
}

#[test]
fn standalone_idle_timeout_update_requires_running_daemon_and_valid_value() {
    let runtime = TestDaemon::new_runtime();

    let mut no_daemon = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["--idle-timeout", "1"])
        .env("BAT_RUNTIME_DIR", &runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("send standalone update");
    assert!(
        !no_daemon.wait().expect("wait for no-daemon update").success(),
        "standalone update unexpectedly started a daemon"
    );
    assert!(!get_endpoint_path_in(&runtime).exists());

    let mut invalid = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["--idle-timeout", "-1"])
        .env("BAT_RUNTIME_DIR", &runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("send invalid standalone update");
    assert!(
        !invalid.wait().expect("wait for invalid update").success(),
        "standalone update accepted an invalid value"
    );
    assert!(!get_endpoint_path_in(&runtime).exists());

    fs::remove_dir(&runtime).expect("remove test runtime");
}

#[test]
fn zero_timeout_update_with_command_keeps_other_clients_and_runs_command() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();
    let other_client = daemon.connect();

    let mut client = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["--idle-timeout", "0", "-c", "printf update-command; exit 7"])
        .env("BAT_RUNTIME_DIR", &daemon.runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start command with timeout update");
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = client.try_wait().expect("check client") {
            break status;
        }
        if Instant::now() >= deadline {
            client.kill().expect("stop timed-out client");
            client.wait().expect("reap timed-out client");
            panic!("command with timeout update timed out");
        }
        thread::sleep(Duration::from_millis(10));
    };
    let mut output = String::new();
    client.stdout.take().unwrap().read_to_string(&mut output).unwrap();
    assert_eq!(status.code(), Some(7));
    assert_eq!(output, "update-command");
    daemon.assert_running();
    drop(other_client);
    assert!(daemon.wait_exit().success());
}

#[test]
fn zero_timeout_update_with_command_on_idle_daemon_runs_before_shutdown() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();
    let mut client = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["--idle-timeout", "0", "-c", "exit 7"])
        .env("BAT_RUNTIME_DIR", &daemon.runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start command with timeout update");
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = client.try_wait().expect("check client") {
            break status;
        }
        if Instant::now() >= deadline {
            client.kill().expect("stop timed-out client");
            client.wait().expect("reap timed-out client");
            panic!("command with timeout update timed out");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(status.code(), Some(7));
    assert!(daemon.wait_exit().success());
}

#[test]
fn connected_client_is_protected_before_its_first_frame() {
    let mut daemon = TestDaemon::spawn(Some("1"), false);
    daemon.wait_ready();
    let mut stream = UnixStream::connect(get_endpoint_path_in(&daemon.runtime)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    thread::sleep(Duration::from_millis(1300));
    daemon.assert_running();
    write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, b"GET_PID".to_vec())).unwrap();
    assert!(read_frame(&mut stream).unwrap().payload.starts_with(b"PID="));
    drop(stream);
    assert!(daemon.wait_exit().success());
}

#[test]
fn command_string_is_not_parsed_as_idle_timeout_option() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();
    let mut client = Command::new(env!("CARGO_BIN_EXE_bat"))
        .args(["-c", "test \"$1\" = --idle-timeout", "--idle-timeout"])
        .env("BAT_RUNTIME_DIR", &daemon.runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start command");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = client.try_wait().unwrap() {
            assert!(status.success(), "command argument parsed as client option: {status}");
            break;
        }
        if Instant::now() >= deadline {
            client.kill().unwrap();
            client.wait().unwrap();
            panic!("command timed out");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn idle_update_restarts_deadline_and_invalid_update_has_no_effect() {
    let mut daemon = TestDaemon::spawn(Some("1"), false);
    daemon.wait_ready();
    thread::sleep(Duration::from_millis(500));
    assert!(run_update(&daemon.runtime, "1").success());
    thread::sleep(Duration::from_millis(600));
    daemon.assert_running();
    assert!(!run_update(&daemon.runtime, "604801").success());
    assert!(daemon.wait_exit().success());
}

#[test]
fn rejected_control_request_does_not_restart_idle_deadline() {
    let mut daemon = TestDaemon::spawn(Some("3"), false);
    daemon.wait_ready();
    thread::sleep(Duration::from_millis(1500));

    let mut stream = UnixStream::connect(get_endpoint_path_in(&daemon.runtime)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    stream.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
    write_frame(
        &mut stream,
        &Frame::new(FRAME_KIND_CONTROL, b"SET_IDLE_TIMEOUT CONTROL invalid".to_vec()),
    )
    .unwrap();
    assert!(read_frame(&mut stream).unwrap().payload.starts_with(b"ERROR "));
    drop(stream);

    let deadline = Instant::now() + Duration::from_millis(2200);
    loop {
        if let Some(status) = daemon.child.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "rejected request restarted idle deadline");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn pending_control_does_not_hide_last_session_disconnect() {
    let mut daemon = TestDaemon::spawn(Some("3"), false);
    daemon.wait_ready();
    let session = daemon.connect();
    let mut control = UnixStream::connect(get_endpoint_path_in(&daemon.runtime)).unwrap();
    control.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    control.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
    thread::sleep(Duration::from_millis(100));
    drop(session);
    thread::sleep(Duration::from_millis(1500));
    daemon.assert_running();
    write_frame(
        &mut control,
        &Frame::new(FRAME_KIND_CONTROL, b"SET_IDLE_TIMEOUT CONTROL invalid".to_vec()),
    )
    .unwrap();
    assert!(read_frame(&mut control).unwrap().payload.starts_with(b"ERROR "));
    drop(control);

    let deadline = Instant::now() + Duration::from_millis(2200);
    loop {
        if let Some(status) = daemon.child.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "pending control masked the last session disconnect");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn zero_timeout_update_can_start_daemon_and_run_command() {
    let mut client = TestDaemon::spawn_client(
        "0",
        &["--idle-timeout", "0", "-c", "exit 7"],
    );
    assert_eq!(client.wait_exit().code(), Some(7));
    let deadline = Instant::now() + Duration::from_secs(5);
    while get_endpoint_path_in(&client.runtime).exists() {
        assert!(Instant::now() < deadline, "zero-timeout daemon did not exit");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn concurrent_idle_updates_complete_and_later_update_wins() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();
    let other_client = daemon.connect();
    thread::scope(|scope| {
        let first = scope.spawn(|| run_update(&daemon.runtime, "1"));
        let second = scope.spawn(|| run_update(&daemon.runtime, "10"));
        assert!(first.join().unwrap().success());
        assert!(second.join().unwrap().success());
    });
    assert!(run_update(&daemon.runtime, "0").success());
    daemon.assert_running();
    drop(other_client);
    assert!(daemon.wait_exit().success());
}

#[test]
fn concurrently_connected_updates_obey_successful_application_order() {
    let mut daemon = TestDaemon::spawn(Some("10"), false);
    daemon.wait_ready();
    let session = daemon.connect();
    let endpoint = get_endpoint_path_in(&daemon.runtime);
    let mut first = UnixStream::connect(&endpoint).unwrap();
    let mut second = UnixStream::connect(&endpoint).unwrap();
    for stream in [&first, &second] {
        stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        stream.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
    }
    write_frame(&mut first, &Frame::new(FRAME_KIND_CONTROL, b"SET_IDLE_TIMEOUT CONTROL 0".to_vec())).unwrap();
    assert_eq!(read_frame(&mut first).unwrap().payload, b"IDLE_TIMEOUT_OK");
    write_frame(&mut second, &Frame::new(FRAME_KIND_CONTROL, b"SET_IDLE_TIMEOUT CONTROL 2".to_vec())).unwrap();
    assert_eq!(read_frame(&mut second).unwrap().payload, b"IDLE_TIMEOUT_OK");
    drop(first);
    drop(second);
    drop(session);
    thread::sleep(Duration::from_millis(1200));
    daemon.assert_running();
    assert!(daemon.wait_exit().success());
}

#[test]
fn idle_update_racing_shutdown_is_applied_or_reports_an_error() {
    for (delay, expected_success) in [(500, Some(true)), (1000, None)] {
        let mut daemon = TestDaemon::spawn(Some("1"), false);
        daemon.wait_ready();
        thread::sleep(Duration::from_millis(delay));
        let (status, diagnostic) = run_update_with_diagnostic(&daemon.runtime, "1");
        if let Some(expected_success) = expected_success {
            assert_eq!(status.success(), expected_success, "{diagnostic}");
        }
        if status.success() {
            thread::sleep(Duration::from_millis(300));
            daemon.assert_running();
        } else {
            assert!(!diagnostic.trim().is_empty(), "update failed without a diagnostic");
        }
        assert!(daemon.wait_exit().success());
    }
}

#[test]
fn zero_timeout_command_racing_shutdown_runs_or_reports_an_error() {
    for delay in [500, 1000] {
        let mut daemon = TestDaemon::spawn(Some("1"), false);
        daemon.wait_ready();
        thread::sleep(Duration::from_millis(delay));
        let (status, diagnostic) = run_client_with_diagnostic(
            &daemon.runtime,
            &["--idle-timeout", "0", "-c", "exit 7"],
        );
        if delay == 500 {
            assert_eq!(status.code(), Some(7), "{diagnostic}");
        } else if status.code() != Some(7) {
            assert!(!status.success(), "command succeeded without its exit status");
            assert!(!diagnostic.trim().is_empty(), "failed command lacked a diagnostic");
        }
        assert!(daemon.wait_exit().success());
        let deadline = Instant::now() + Duration::from_secs(7);
        while get_endpoint_path_in(&daemon.runtime).exists() {
            assert!(Instant::now() < deadline, "replacement daemon did not exit");
            thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn idle_shutdown_waits_for_all_clients_and_restarts_after_reconnect() {
    let mut daemon = TestDaemon::spawn(Some("1"), false);
    daemon.wait_ready();

    let first = daemon.connect();
    thread::sleep(Duration::from_millis(1200));
    daemon.assert_running();
    let second = daemon.connect();
    drop(first);
    thread::sleep(Duration::from_millis(1200));
    daemon.assert_running();
    drop(second);

    thread::sleep(Duration::from_millis(400));
    daemon.assert_running();
    let third = daemon.connect();
    thread::sleep(Duration::from_millis(1200));
    daemon.assert_running();
    drop(third);

    let disconnected = Instant::now();
    thread::sleep(Duration::from_millis(400));
    daemon.assert_running();
    assert!(daemon.wait_exit().success());
    assert!(disconnected.elapsed() >= Duration::from_millis(900));
    assert!(!get_endpoint_path_in(&daemon.runtime).exists());
}

#[test]
fn idle_shutdown_after_client_disconnects_during_command() {
    let mut daemon = TestDaemon::spawn(Some("1"), false);
    daemon.wait_ready();
    let mut stream = daemon.connect();
    let mut invocation = b"INVOKE\0/\0".to_vec();
    invocation.extend_from_slice(&2_u32.to_le_bytes());
    invocation.extend_from_slice(b"-c\0printf READY; sleep 10\0");
    invocation.extend_from_slice(&0_u32.to_le_bytes());
    write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, invocation)).unwrap();
    let mut output = Vec::new();
    while output.len() < 5 {
        let frame = read_frame(&mut stream).expect("command output");
        output.extend_from_slice(&frame.payload);
    }
    assert_eq!(output, b"READY");
    drop(stream);

    assert!(daemon.wait_exit().success());
}
