use bat::{get_endpoint_path, get_runtime_dir, is_debug_enabled, is_peer_authorized, parse_idle_timeout, read_frame, write_frame};
use std::fs::{File, OpenOptions, TryLockError};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{env, thread};

struct IdleState {
    clients: usize,
    pending: usize,
    idle_since: Instant,
    idle_timeout: Duration,
}

enum LeaseKind {
    Pending,
    Control,
    Session,
}

struct ClientLease {
    state: Arc<Mutex<IdleState>>,
    kind: LeaseKind,
}

impl ClientLease {
    fn start_session(&mut self, timeout: Option<Duration>) {
        let mut state = self.state.lock().unwrap();
        state.pending -= 1;
        state.clients += 1;
        if let Some(timeout) = timeout {
            state.idle_timeout = timeout;
            state.idle_since = Instant::now();
        }
        self.kind = LeaseKind::Session;
    }
}

impl Drop for ClientLease {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap();
        match self.kind {
            LeaseKind::Pending => {
                state.pending -= 1;
                if state.clients == 0 {
                    state.idle_since = Instant::now();
                }
            }
            LeaseKind::Control => state.pending -= 1,
            LeaseKind::Session => {
                state.clients -= 1;
                if state.clients == 0 {
                    state.idle_since = Instant::now();
                }
            }
        }
    }
}

struct EndpointGuard {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl Drop for EndpointGuard {
    fn drop(&mut self) {
        match std::fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.file_type().is_socket()
                && metadata.dev() == self.device && metadata.ino() == self.inode => {
                if let Err(error) = std::fs::remove_file(&self.path) {
                    eprintln!("Failed to remove daemon endpoint: {}", error);
                }
            }
            Ok(_) => eprintln!("Daemon endpoint changed; not removing it"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => eprintln!("Failed to inspect daemon endpoint: {}", error),
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{}", error);
        std::process::exit(1);
    }
}

fn setup_logging() {
    if let Ok(runtime_dir) = get_runtime_dir() {
        let log_path = runtime_dir.join("batd.log");
        if let Ok(file) = File::create(log_path) {
            // This is a simple hack to redirect stderr to a file
            let fd = file.as_raw_fd();
            unsafe {
                libc::dup2(fd, 2);
            }
        }
    }
}

mod libc {
    extern "C" {
        pub fn dup2(oldfd: i32, newfd: i32) -> i32;
    }
}

/// Only the holder of this lock may replace or remove the endpoint; the file
/// itself is never removed. Returns `None` if another daemon serves the endpoint.
fn claim_endpoint(endpoint: &Path) -> Result<Option<File>, String> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(endpoint.with_extension("lock"))
        .map_err(|e| format!("Failed to open daemon lock: {}", e))?;
    // The holder may still be starting up or shutting down.
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(Some(lock)),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => return Err(format!("Failed to lock daemon endpoint: {}", e)),
        }
        if UnixStream::connect(endpoint).is_ok() {
            return Ok(None);
        }
        if Instant::now() >= deadline {
            return Err("Another daemon holds the lock but does not accept connections".to_string());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn run() -> Result<(), String> {
    let idle_timeout = parse_idle_timeout(env::var_os("BAT_IDLE_TIMEOUT_SECS").as_deref())?;
    let session_bin = match env::args().nth(1) {
        Some(path) => path,
        None => env::current_exe()
            .map_err(|e| format!("Could not find own executable: {}", e))?
            .with_file_name("bat-session")
            .to_string_lossy()
            .into_owned(),
    };
    let mut startup_reservation = if idle_timeout.is_zero()
        && env::args().nth(2).as_deref() == Some("--await-first-client")
    {
        Some(Instant::now() + Duration::from_secs(5))
    } else {
        None
    };

    let path = get_endpoint_path().expect("Failed to get endpoint path");
    // Declared before the endpoint guard, so it is released after the endpoint is gone.
    let Some(_lock) = claim_endpoint(&path)? else {
        eprintln!("BATD_ALREADY_RUNNING");
        return Ok(());
    };
    
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            eprintln!("BATD_ADDR_IN_USE");
            // Check if it's a stale socket
            match UnixStream::connect(&path) {
                Ok(_) => {
                    eprintln!("BATD_ALREADY_RUNNING");
                    // Already running
                    return Ok(());
                }
                Err(e) => {
                    eprintln!("BATD_STALE_SOCKET_DETECTED error={}", e);
                    // Stale socket, remove and retry
                    let _ = std::fs::remove_file(&path);
                    UnixListener::bind(&path).expect("Failed to bind after removing stale socket")
                }
            }
        }
        Err(e) => panic!("Failed to bind: {}", e),
    };

    let metadata = std::fs::symlink_metadata(&path).expect("Failed to inspect daemon endpoint");
    let _endpoint_guard = EndpointGuard { path, device: metadata.dev(), inode: metadata.ino() };
    listener.set_nonblocking(true).expect("Failed to configure daemon endpoint");
    let state = Arc::new(Mutex::new(IdleState {
        clients: 0,
        pending: 0,
        idle_since: Instant::now(),
        idle_timeout,
    }));
    println!("BATD_READY");
    // Only now: startup errors belong to the caller, and a second daemon must
    // not truncate the log of the one already running.
    setup_logging();

    let debug = is_debug_enabled();
    loop {
        let wait = {
            let state = state.lock().unwrap();
            if state.clients == 0 && state.pending == 0 {
                let idle_timeout = state.idle_timeout;
                let remaining = match startup_reservation {
                    Some(deadline) => deadline.checked_duration_since(Instant::now()),
                    None => idle_timeout.checked_sub(state.idle_since.elapsed()),
                };
                match remaining {
                    Some(remaining) if !remaining.is_zero() => remaining.min(Duration::from_millis(100)),
                    _ => break,
                }
            } else {
                Duration::from_millis(100)
            }
        };
        let mut fd = bat::pollfd { fd: listener.as_raw_fd(), events: bat::POLLIN, revents: 0 };
        let ready = unsafe { bat::poll(&mut fd, 1, (wait.as_millis().max(1)) as i32) };
        if ready < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(format!("BATD_ACCEPT_ERROR {}", error));
        }
        if ready == 0 {
            continue;
        }
        if fd.revents & bat::POLLIN == 0 {
            return Err(format!("BATD_ACCEPT_ERROR endpoint poll events {}", fd.revents));
        }
        let stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(error) => {
                eprintln!("BATD_ACCEPT_ERROR {}", error);
                continue;
            }
        };
        match is_peer_authorized(&stream) {
            Ok(true) => {}
            Ok(false) => {
                eprintln!("BATD_REJECTED_UNAUTHORIZED");
                continue;
            }
            Err(error) => {
                eprintln!("BATD_AUTH_ERROR {}", error);
                continue;
            }
        }
        if debug {
            eprintln!("[DEBUG] Connection accepted");
        }
        startup_reservation = None;
        let shared_state = Arc::clone(&state);
        state.lock().unwrap().pending += 1;
        let lease = ClientLease { state: Arc::clone(&state), kind: LeaseKind::Pending };
        let bin = session_bin.clone();
        if let Err(error) = thread::Builder::new().spawn(move || {
            handle_client(stream, bin, shared_state, lease);
        }) {
            eprintln!("Failed to start client handler: {}", error);
        }
    }
    Ok(())
}

fn report_session_start_failure(client_stream: &mut UnixStream, reason: &str) {
    eprintln!("{}", reason);
    let payload = format!("ERROR Failed to start session: {}", reason).into_bytes();
    if let Err(error) = write_frame(client_stream, &bat::Frame::new(bat::FRAME_KIND_CONTROL, payload)) {
        eprintln!("Failed to report session start failure: {}", error);
    }
}

fn handle_client(
    mut client_stream: UnixStream,
    session_bin: String,
    state: Arc<Mutex<IdleState>>,
    mut lease: ClientLease,
) {
    let debug = is_debug_enabled();
    if debug {
        eprintln!("[DEBUG] Handling client, spawning session: {}", session_bin);
    }
    let first = match read_frame(&mut client_stream) {
        Ok(frame) => frame,
        Err(_) => return,
    };
    let mut initial_frame = Some(first);
    if let Some(frame) = &initial_frame {
        if frame.kind == bat::FRAME_KIND_CONTROL {
            if let Some(request) = frame.payload.strip_prefix(b"SET_IDLE_TIMEOUT ") {
                lease.kind = LeaseKind::Control;
                let request = match std::str::from_utf8(request) {
                    Ok(request) => request,
                    Err(error) => {
                        eprintln!("Invalid idle timeout request: {}", error);
                        return;
                    }
                };
                let (mode, value) = match request.split_once(' ') {
                    Some((mode @ ("CONTROL" | "SESSION"), value)) => (mode, value),
                    _ => {
                        eprintln!("Invalid idle timeout request");
                        return;
                    }
                };
                let timeout = match parse_idle_timeout(Some(std::ffi::OsStr::new(value))) {
                    Ok(timeout) => timeout,
                    Err(error) => {
                        let payload = format!("ERROR {}", error).into_bytes();
                        if let Err(write_error) = write_frame(
                            &mut client_stream,
                            &bat::Frame::new(bat::FRAME_KIND_CONTROL, payload),
                        ) {
                            eprintln!("Failed to report idle timeout error: {}", write_error);
                        }
                        return;
                    }
                };
                if mode == "SESSION" {
                    lease.start_session(Some(timeout));
                } else {
                    let mut idle_state = state.lock().unwrap();
                    idle_state.idle_timeout = timeout;
                    idle_state.idle_since = Instant::now();
                }
                if let Err(error) = write_frame(
                    &mut client_stream,
                    &bat::Frame::new(bat::FRAME_KIND_CONTROL, b"IDLE_TIMEOUT_OK".to_vec()),
                ) {
                    eprintln!("Failed to acknowledge idle timeout update: {}", error);
                    return;
                }
                if mode == "CONTROL" {
                    return;
                }
                initial_frame = None;
            }
        }
    }
    if matches!(lease.kind, LeaseKind::Pending) {
        lease.start_session(None);
    }

    let mut cmd = Command::new(session_bin);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());

    let mut session_guard = match bat::spawn_with_pgid(cmd) {
        Ok(g) => g,
        Err(e) => {
            report_session_start_failure(&mut client_stream, &format!("Failed to spawn session: {}", e));
            return;
        }
    };

    let session_stdin = session_guard.child_mut().stdin.take().expect("Failed to take session stdin");
    let mut session_stdout = session_guard.child_mut().stdout.take().expect("Failed to take session stdout");

    // Wait for SESSION_READY from session_stdout
    use std::io::BufRead;
    let mut reader = std::io::BufReader::new(&mut session_stdout);
    let mut line = String::new();
    if let Err(e) = reader.read_line(&mut line) {
        report_session_start_failure(&mut client_stream, &format!("Failed to read SESSION_READY: {}", e));
        return;
    }
    if !line.contains("SESSION_READY") {
        report_session_start_failure(&mut client_stream, &format!("Session not ready: {:?}", line));
        return;
    }

    if debug {
        eprintln!("[DEBUG] Proxying Client <-> Session");
    }
    let mut client_read = client_stream.try_clone().expect("Failed to clone client stream");
    let mut session_stdin_write = session_stdin;
    if let Some(frame) = initial_frame {
        if write_frame(&mut session_stdin_write, &frame).is_err() {
            return;
        }
    }

    // Proxy Client -> Session (using frames)
    let t1 = thread::spawn(move || loop {
        match read_frame(&mut client_read) {
            Ok(frame) => {
                if write_frame(&mut session_stdin_write, &frame).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    });

    // Proxy Session -> Client (using frames)
    // When the client is gone, keep draining so that the session can end its command
    // before the guard stops the session.
    let mut client_open = true;
    while let Ok(frame) = read_frame(&mut reader) {
        if client_open && write_frame(&mut client_stream, &frame).is_err() {
            client_open = false;
            let _ = client_stream.shutdown(std::net::Shutdown::Both);
        }
    }
    
    // Ensure client sees closure and break Client -> Session thread
    let _ = client_stream.shutdown(std::net::Shutdown::Both);
    let _ = t1.join();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn idle_timeout_defaults_and_bounds() {
        assert_eq!(parse_idle_timeout(None).unwrap(), Duration::from_secs(3600));
        assert_eq!(parse_idle_timeout(Some(OsStr::new("0"))).unwrap(), Duration::ZERO);
        assert_eq!(parse_idle_timeout(Some(OsStr::new("604800"))).unwrap(), Duration::from_secs(604800));
        assert!(parse_idle_timeout(Some(&OsString::from_vec(vec![0xff]))).is_err());
    }
}
