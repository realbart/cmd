use bat::{get_endpoint_path, is_peer_authorized, get_peer_credentials};
use std::os::unix::net::{UnixListener, UnixStream};
use std::fs;

#[test]
fn test_peer_authentication() {
    let tmp_dir = "/tmp/bat_test_auth";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    let path = get_endpoint_path().expect("Failed to get endpoint path");
    let listener = UnixListener::bind(&path).expect("Failed to bind");
    
    let _client = UnixStream::connect(&path).expect("Failed to connect");
    let (server_stream, _) = listener.accept().expect("Failed to accept");
    
    let is_auth = is_peer_authorized(&server_stream).expect("Failed to check auth");
    assert!(is_auth, "Peer should be authorized (same user)");
    
    let creds = get_peer_credentials(&server_stream).expect("Failed to get creds");
    assert_eq!(creds.uid, unsafe { libc::getuid() });
}

mod libc {
    extern "C" {
        pub fn getuid() -> u32;
    }
}
