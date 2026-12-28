use bat::{get_endpoint_path_in, read_frame, write_frame, Frame, FRAME_KIND_CONTROL};
use std::fs;
use std::io::Read;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct OwnedProcess(Child);

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct RuntimeDir(PathBuf);

impl RuntimeDir {
    /// A runtime directory holding the endpoint a crashed daemon left behind.
    fn with_stale_endpoint() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bat-race-{}-{unique}", std::process::id()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .expect("create runtime directory");
        drop(UnixListener::bind(get_endpoint_path_in(&path)).expect("create stale endpoint"));
        Self(path)
    }
}

impl Drop for RuntimeDir {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("Failed to remove {}: {error}", self.0.display());
        }
    }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn daemons_starting_together_leave_one_reachable_daemon() {
    for round in 0..50 {
        let runtime = RuntimeDir::with_stale_endpoint();
        let mut daemons: Vec<OwnedProcess> = (0..8)
            .map(|_| {
                let child = Command::new(env!("CARGO_BIN_EXE_batd"))
                    .arg(env!("CARGO_BIN_EXE_bat-session"))
                    .env("BAT_RUNTIME_DIR", &runtime.0)
                    .env_remove("BAT_IDLE_TIMEOUT_SECS")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("start daemon");
                OwnedProcess(child)
            })
            .collect();

        wait_until(&format!("a single daemon in round {round}"), || {
            daemons.retain_mut(|daemon| match daemon.0.try_wait().expect("check daemon") {
                Some(status) => {
                    assert!(status.success(), "round {round}: daemon failed: {status}");
                    false
                }
                None => true,
            });
            daemons.len() <= 1
        });
        assert_eq!(daemons.len(), 1, "round {round}: no daemon left");

        let mut connected = None;
        wait_until("the endpoint", || {
            connected = UnixStream::connect(get_endpoint_path_in(&runtime.0)).ok();
            connected.is_some()
        });
        let mut stream = connected.unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write_frame(&mut stream, &Frame::new(FRAME_KIND_CONTROL, b"GET_PID".to_vec()))
            .expect("send request");
        let response = read_frame(&mut stream).expect("session response");
        assert!(response.payload.starts_with(b"PID="), "{response:?}");
    }
}

#[test]
fn clients_starting_together_recover_from_a_crashed_daemon() {
    for round in 0..3 {
        let runtime = RuntimeDir::with_stale_endpoint();
        let mut clients: Vec<OwnedProcess> = (0..8)
            .map(|_| {
                let child = Command::new(env!("CARGO_BIN_EXE_bat"))
                    .args(["-c", "printf ok"])
                    .env("BAT_RUNTIME_DIR", &runtime.0)
                    .env("BAT_IDLE_TIMEOUT_SECS", "1")
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .expect("start client");
                OwnedProcess(child)
            })
            .collect();

        for client in &mut clients {
            let mut status = None;
            wait_until("a client", || {
                status = client.0.try_wait().expect("check client");
                status.is_some()
            });
            let (mut output, mut errors) = (String::new(), String::new());
            client.0.stdout.take().unwrap().read_to_string(&mut output).unwrap();
            client.0.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
            assert!(status.unwrap().success(), "round {round}: {errors}");
            assert_eq!(output, "ok", "round {round}: {errors}");
        }

        // The daemon the clients started removes its endpoint when it goes idle.
        wait_until("the idle daemon to stop", || {
            !get_endpoint_path_in(&runtime.0).exists()
        });
    }
}
