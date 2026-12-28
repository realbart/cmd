use std::process::{Command, Stdio};
use std::time::Duration;
use std::fs;
use std::sync::Mutex;
use bat::get_endpoint_path;

static TEST_LOCK: Mutex<()> = Mutex::new(());

struct CleanupGuard;
impl CleanupGuard {
    fn new() -> Self {
        Self::clean();
        Self
    }
    fn clean() {
        let _ = Command::new("pkill").args(&["-9", "-x", "batd"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let _ = Command::new("pkill").args(&["-9", "-x", "bat-session"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let _ = Command::new("pkill").args(&["-9", "-x", "bat"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
impl Drop for CleanupGuard {
    fn drop(&mut self) {
        Self::clean();
    }
}

#[test]
fn test_concurrent_client_startup() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    
    let tmp_dir = "/tmp/bat_test_concurrent";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    // Start 5 clients concurrently
    let mut clients = Vec::new();
    for _ in 0..5 {
        clients.push(Command::new("target/debug/bat")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to start bat"));
    }
    
    // Wait for them to stabilize
    std::thread::sleep(Duration::from_secs(2));
    
    // Verify only one functional batd is running (not defunct)
    let output = Command::new("ps").args(&["-C", "batd", "-o", "state="]).output().expect("ps failed");
    let states = String::from_utf8_lossy(&output.stdout);
    let functional_count = states.lines().filter(|s| !s.contains('Z')).count();
    
    assert_eq!(functional_count, 1, "Expected exactly one functional batd process, found states: \n{}", states);
    
    // Check if the socket exists
    let path = get_endpoint_path().unwrap();
    assert!(path.exists());
    
    // Cleanup
    for mut client in clients {
        let _ = client.kill();
        let _ = client.wait();
    }
}
