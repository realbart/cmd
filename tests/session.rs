use bat::{spawn_and_wait_for_ready, get_endpoint_path, read_frame, write_frame, Frame, FRAME_KIND_CONTROL};
use std::process::{Command, Stdio};
use std::time::Duration;
use std::fs;

struct CleanupGuard;
impl CleanupGuard {
    fn new() -> Self {
        Self::clean();
        Self
    }
    fn clean() {
        let _ = std::process::Command::new("pkill").args(&["-9", "-x", "batd"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let _ = std::process::Command::new("pkill").args(&["-9", "-x", "bat-session"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let _ = std::process::Command::new("pkill").args(&["-9", "-x", "bat"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    }
}
impl Drop for CleanupGuard {
    fn drop(&mut self) {
        Self::clean();
    }
}

#[test]
fn test_session_isolation() {
    let _cleanup = CleanupGuard::new();
    let tmp_dir = "/tmp/bat_test_session_isolation";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    // Find the binaries
    let batd_bin = "target/debug/batd";
    let session_bin = "target/debug/bat-session";
    
    // Start batd
    let mut cmd = Command::new(batd_bin);
    cmd.arg(session_bin);
    
    let result = spawn_and_wait_for_ready(cmd, "BATD_READY", Duration::from_secs(5));
    assert!(result.is_ok());
    let _guard = result.unwrap();
    
    let path = get_endpoint_path().unwrap();
    
    // Client 1
    let mut client1 = std::os::unix::net::UnixStream::connect(&path).unwrap();
    write_frame(&mut client1, &Frame::new(FRAME_KIND_CONTROL, b"SET_ENV VAR=VALUE1".to_vec())).unwrap();
    let resp1 = read_frame(&mut client1).unwrap();
    assert_eq!(resp1.payload, b"OK");
    
    // Client 2
    let mut client2 = std::os::unix::net::UnixStream::connect(&path).unwrap();
    write_frame(&mut client2, &Frame::new(FRAME_KIND_CONTROL, b"SET_ENV VAR=VALUE2".to_vec())).unwrap();
    let resp2 = read_frame(&mut client2).unwrap();
    assert_eq!(resp2.payload, b"OK");
    
    // Check Client 1's env
    write_frame(&mut client1, &Frame::new(FRAME_KIND_CONTROL, b"GET_ENV VAR".to_vec())).unwrap();
    let resp1_get = read_frame(&mut client1).unwrap();
    assert_eq!(resp1_get.payload, b"VALUE1");
    
    // Check Client 2's env
    write_frame(&mut client2, &Frame::new(FRAME_KIND_CONTROL, b"GET_ENV VAR".to_vec())).unwrap();
    let resp2_get = read_frame(&mut client2).unwrap();
    assert_eq!(resp2_get.payload, b"VALUE2");
}
