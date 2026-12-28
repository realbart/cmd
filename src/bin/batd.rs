use bat::{get_endpoint_path, is_peer_authorized, read_frame, write_frame, ChildGuard};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Command, Stdio};
use std::time::Duration;
use std::{env, thread};

fn main() {
    let session_bin = env::args().nth(1).unwrap_or_else(|| "bat-session".to_string());

    let path = get_endpoint_path().expect("Failed to get endpoint path");
    
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            eprintln!("BATD_ADDR_IN_USE");
            // Check if it's a stale socket
            match UnixStream::connect(&path) {
                Ok(_) => {
                    eprintln!("BATD_ALREADY_RUNNING");
                    // Already running
                    return;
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

    println!("BATD_READY");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                if is_peer_authorized(&s).unwrap_or(false) {
                    eprintln!("BATD_ACCEPTED");
                    let bin = session_bin.clone();
                    thread::spawn(move || {
                        handle_client(s, bin);
                    });
                } else {
                    eprintln!("BATD_REJECTED_UNAUTHORIZED");
                }
            }
            Err(e) => {
                eprintln!("BATD_ACCEPT_ERROR {}", e);
            }
        }
    }
}

fn handle_client(mut client_stream: UnixStream, session_bin: String) {
    let mut cmd = Command::new(session_bin);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());

    let mut session_guard = match bat::spawn_with_pgid(cmd) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to spawn session: {}", e);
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
        eprintln!("Failed to read SESSION_READY: {}", e);
        return;
    }
    if !line.contains("SESSION_READY") {
        eprintln!("Session not ready: {}", line);
        return;
    }

    let mut client_read = client_stream.try_clone().expect("Failed to clone client stream");
    let mut session_stdin_write = session_stdin;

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
    loop {
        match read_frame(&mut reader) {
            Ok(frame) => {
                if write_frame(&mut client_stream, &frame).is_err() {
                    break;
                }
            }
            Err(_) => {
                break;
            }
        }
    }
    
    // Ensure client sees closure and break Client -> Session thread
    let _ = client_stream.shutdown(std::net::Shutdown::Both);
    let _ = t1.join();
}
