use bat::{get_endpoint_path, get_endpoint_path_in};
use std::os::unix::net::UnixListener;
use std::fs;
use std::path::PathBuf;

#[test]
fn test_endpoint_path_isolation() {
    let tmp_dir = PathBuf::from("/tmp/bat_test_isolation");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).unwrap();
    
    let path = get_endpoint_path_in(&tmp_dir);
    assert!(path.to_str().unwrap().contains("/tmp/bat_test_isolation"));
    assert!(path.to_str().unwrap().contains("batd.sock"));
}

#[test]
fn test_endpoint_listen_connect() {
    let tmp_dir = "/tmp/bat_test_listen";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    let path = get_endpoint_path().expect("Failed to get endpoint path");
    
    let listener = UnixListener::bind(&path).expect("Failed to bind to endpoint");
    
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        use std::io::Write;
        stream.write_all(b"WORLD").unwrap();
    });
    
    use std::io::Read;
    let mut client = std::os::unix::net::UnixStream::connect(&path).expect("Failed to connect");
    let mut buf = [0u8; 5];
    client.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"WORLD");
    
    handle.join().unwrap();
}
