use bat::{get_endpoint_path, read_frame, write_frame, Frame, FRAME_KIND_DATA, FRAME_KIND_CONTROL};
use std::process::{Command, Stdio};
use std::time::Duration;
use std::fs;
use std::io::{BufRead, BufReader};
use std::sync::Mutex;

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

extern "C" {
    fn posix_openpt(flags: i32) -> i32;
    fn grantpt(fd: i32) -> i32;
    fn unlockpt(fd: i32) -> i32;
    fn ptsname(fd: i32) -> *const i8;
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    #[link_name = "write"]
    fn libc_write(fd: i32, buf: *const u8, count: usize) -> isize;
    #[link_name = "read"]
    fn libc_read(fd: i32, buf: *mut u8, count: usize) -> isize;
}

const O_RDWR: i32 = 2;
const O_NOCTTY: i32 = 256;
const TIOCSWINSZ: u64 = 0x5414;
const SIGWINCH: i32 = 28;

#[repr(C)]
struct WinSize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

#[test]
fn test_terminal_dimensions_forwarding() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    let tmp_dir = "/tmp/bat_test_terminal";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);

    // Start batd
    let mut batd = Command::new("target/debug/batd")
        .arg("target/debug/bat-session")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start batd");

    let batd_stdout = batd.stdout.take().unwrap();
    let mut ready_reader = BufReader::new(batd_stdout);
    let mut line = String::new();
    ready_reader.read_line(&mut line).unwrap();
    assert!(line.contains("BATD_READY"));

    let batd_stderr = batd.stderr.take().unwrap();
    let diag_reader = BufReader::new(batd_stderr);

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in diag_reader.lines() {
            if let Ok(l) = line {
                if l.starts_with("SESSION_WINCH ") {
                    let _ = tx.send(l);
                }
            }
        }
    });

    // Create PTY
    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    assert!(master_fd >= 0);
    unsafe { grantpt(master_fd) };
    unsafe { unlockpt(master_fd) };
    let slave_name_ptr = unsafe { ptsname(master_fd) };
    let slave_name = unsafe { std::ffi::CStr::from_ptr(slave_name_ptr) }.to_str().unwrap();

    // Set initial PTY size
    let mut ws = WinSize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    unsafe { ioctl(master_fd, TIOCSWINSZ, &ws) };

    // Spawn bat in the PTY
    let mut bat = Command::new("target/debug/bat")
        .stdin(fs::File::open(slave_name).unwrap())
        .stdout(fs::File::open(slave_name).unwrap())
        .spawn()
        .expect("Failed to start bat");

    // We should get the initial size
    let first_winch = rx.recv_timeout(Duration::from_secs(5)).expect("Did not receive first WINCH");
    assert!(first_winch.contains("24x80"));

    // Update PTY size and send SIGWINCH to bat
    ws.ws_row = 30;
    ws.ws_col = 100;
    unsafe { ioctl(master_fd, TIOCSWINSZ, &ws) };
    unsafe { kill(bat.id() as i32, SIGWINCH) };

    let second_winch = rx.recv_timeout(Duration::from_secs(5)).expect("Did not receive second WINCH");
    assert!(second_winch.contains("30x100"));

    // Test data forwarding (Step 07)
    let test_data = b"HELLO_PTY";
    let _ = unsafe { libc_write(master_fd, test_data.as_ptr(), test_data.len()) };

    let mut response = vec![0u8; test_data.len()];
    let n = unsafe { libc_read(master_fd, response.as_mut_ptr(), response.len()) };
    assert_eq!(n, test_data.len() as isize);
    assert_eq!(&response, test_data);

    // Test raw mode (Step 08)
    // 1. Enable raw mode via session command
    let _ = unsafe { libc_write(master_fd, b"TOGGLE_RAW_ON".as_ptr(), 13) };
    std::thread::sleep(Duration::from_millis(1000));
    
    // Clear any echoes from the toggle command
    let mut drain = [0u8; 1024];
    loop {
        let mut count = 0i32;
        unsafe { ioctl(master_fd, 0x541B, &mut count) };
        if count <= 0 { break; }
        unsafe { libc_read(master_fd, drain.as_mut_ptr(), std::cmp::min(drain.len(), count as usize)) };
    }

    // 2. Verify raw mode: no TTY echo, only session echo.
    // If raw mode is ON in bat, it should have disabled ECHO on the REAL terminal.
    // In our test, bat's "real terminal" is the slave. 
    // So bat calls tcsetattr(slave, ... ~ECHO).
    let _ = unsafe { libc_write(master_fd, b"Z".as_ptr(), 1) };
    std::thread::sleep(Duration::from_millis(200));
    let mut resp = [0u8; 10];
    let n = unsafe { libc_read(master_fd, resp.as_mut_ptr(), 10) };
    // We expect exactly 1 byte (the session echo). If ECHO was on, we'd get 2.
    assert_eq!(n, 1, "Expected exactly 1 byte in raw mode, got {}", n);
    assert_eq!(resp[0], b'Z');

    // 3. Disable raw mode
    let _ = unsafe { libc_write(master_fd, b"TOGGLE_RAW_OFF".as_ptr(), 14) };
    std::thread::sleep(Duration::from_millis(500));

    // Cleanup
    let _ = bat.kill();
    let _ = bat.wait();
    let _ = batd.kill();
    let _ = batd.wait();
}

#[test]
fn test_interactive_shell_spawn() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    let tmp_dir = "/tmp/bat_test_shell";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);

    // Start batd
    let mut batd = Command::new("target/debug/batd")
        .arg("target/debug/bat-session")
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start batd");

    let mut batd_stdout = batd.stdout.take().unwrap();
    let mut ready_reader = BufReader::new(batd_stdout);
    let mut line = String::new();
    ready_reader.read_line(&mut line).unwrap();
    assert!(line.contains("BATD_READY"));

    let path = get_endpoint_path().unwrap();
    let mut client = std::os::unix::net::UnixStream::connect(&path).unwrap();

    // Spawn a shell that echoes a secret
    let secret = "SECRET_123";
    let spawn_msg = format!("SPAWN echo {}", secret);
    write_frame(&mut client, &Frame::new(FRAME_KIND_CONTROL, spawn_msg.into_bytes())).unwrap();

    // The shell will run and write to its PTY, which bat-session proxies back to us as DATA frames.
    let resp = read_frame(&mut client).unwrap();
    assert_eq!(resp.kind, FRAME_KIND_DATA);
    let _ = batd.kill();
    let _ = batd.wait();
}

#[test]
fn test_terminal_restoration_on_signal() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    let tmp_dir = "/tmp/bat_test_restore";
    let _ = fs::remove_dir_all(tmp_dir);
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);

    // Start batd
    let mut batd = Command::new("target/debug/batd")
        .arg("target/debug/bat-session")
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start batd");

    let mut batd_stdout = batd.stdout.take().unwrap();
    let mut ready_reader = BufReader::new(batd_stdout);
    let mut line = String::new();
    ready_reader.read_line(&mut line).unwrap();

    // Create PTY
    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    unsafe { grantpt(master_fd); unlockpt(master_fd); }
    let slave_name = unsafe { std::ffi::CStr::from_ptr(ptsname(master_fd)) }.to_str().unwrap();

    // Spawn bat in the PTY
    let mut bat = Command::new("target/debug/bat")
        .stdin(fs::File::open(slave_name).unwrap())
        .stdout(fs::File::open(slave_name).unwrap())
        .spawn()
        .expect("Failed to start bat");

    std::thread::sleep(Duration::from_millis(500));

    // Enable raw mode via session
    let _ = unsafe { libc_write(master_fd, b"TOGGLE_RAW_ON".as_ptr(), 13) };
    std::thread::sleep(Duration::from_millis(1500));

    // Drain everything
    let mut drain = [0u8; 1024];
    loop {
        let mut count = 0i32;
        unsafe { ioctl(master_fd, 0x541B, &mut count) };
        if count <= 0 { break; }
        unsafe { libc_read(master_fd, drain.as_mut_ptr(), std::cmp::min(drain.len(), count as usize)) };
    }

    // Verify raw mode is ON (no TTY echo, only session echo)
    let _ = unsafe { libc_write(master_fd, b"X".as_ptr(), 1) };
    std::thread::sleep(Duration::from_millis(500));
    let mut buf = [0u8; 10];
    let mut count = 0i32;
    unsafe { ioctl(master_fd, 0x541B, &mut count) };
    let n = if count > 0 {
        unsafe { libc_read(master_fd, buf.as_mut_ptr(), 10) }
    } else {
        0
    };
    assert_eq!(n, 1, "Expected exactly 1 byte (session echo) in raw mode, got {}. Buf: {:?}", n, &buf[..n as usize]);
    assert_eq!(buf[0], b'X');

    // Send SIGTERM to bat
    unsafe { kill(bat.id() as i32, 15) };
    let _ = bat.wait();
    std::thread::sleep(Duration::from_millis(500));

    // Drain again
    while unsafe { ioctl(master_fd, 0x541B, &mut 0) } > 0 {
        unsafe { libc_read(master_fd, drain.as_mut_ptr(), drain.len()) };
    }

    // Verify ECHO is restored on the PTY (TTY echo)
    let _ = unsafe { libc_write(master_fd, b"Y".as_ptr(), 1) };
    std::thread::sleep(Duration::from_millis(500));
    let n2 = unsafe { libc_read(master_fd, buf.as_mut_ptr(), 10) };
    assert_eq!(n2, 1, "Expected exactly 1 byte (TTY echo) after restoration, got {}", n2);
    assert_eq!(buf[0], b'Y');

    let _ = batd.kill();
    let _ = batd.wait();
}
