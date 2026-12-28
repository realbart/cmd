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
fn test_automatic_daemon_startup() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    
    let tmp_dir = "/tmp/bat_test_startup";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    // Ensure daemon is NOT running (pkill in CleanupGuard already did this)
    
    // Run bat. It should start batd.
    // Use target/debug/bat specifically.
    let mut bat = Command::new("target/debug/bat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start bat");
        
    // Wait a bit for it to connect
    std::thread::sleep(Duration::from_secs(1));
    
    // Check if the socket exists
    let path = get_endpoint_path().unwrap();
    assert!(path.exists(), "Daemon socket should have been created by automatic startup");
    
    // Cleanup
    let _ = bat.kill();
    let _ = bat.wait();
}
