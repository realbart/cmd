use std::process::{Command, Stdio};
use std::time::Duration;
use std::fs;
use std::sync::Mutex;
use std::io::BufRead;
use bat::{get_endpoint_path, read_frame, Frame, FRAME_KIND_DATA};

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
fn test_invocation_args_and_cwd() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    
    let tmp_dir = "/tmp/bat_test_invocation";
    let _ = fs::remove_dir_all(tmp_dir);
    let work_dir = format!("{}/work", tmp_dir);
    fs::create_dir_all(&work_dir).unwrap();
    
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    // Start batd manually so we can see its output
    let mut batd = Command::new("target/debug/batd")
        .arg("target/debug/bat-session")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start batd");
    
    let mut batd_stdout = batd.stdout.take().unwrap();
    let mut ready_reader = std::io::BufReader::new(batd_stdout);
    let mut line = String::new();
    let _ = ready_reader.read_line(&mut line);
    
    let batd_stderr = batd.stderr.take().unwrap();
    std::thread::spawn(move || {
        let reader = std::io::BufReader::new(batd_stderr);
        for line in std::io::BufRead::lines(reader) {
            if let Ok(l) = line {
                eprintln!("BATD_STDERR: {}", l);
            }
        }
    });

    // Run bat with args and in a specific CWD
    let root = std::env::current_dir().unwrap();
    let bat_bin = root.join("target/debug/bat");
    
    let mut bat = Command::new(bat_bin)
        .args(&["-c", "pwd; echo ARGS: \"$@\""])
        .arg("--")
        .arg("arg with space")
        .arg("")
        .arg("final")
        .current_dir(&work_dir)
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start bat");
        
    let mut stdout = bat.stdout.take().unwrap();
    let mut output = Vec::new();
    std::io::copy(&mut stdout, &mut output).unwrap();
    let s = String::from_utf8_lossy(&output);
    
    assert!(s.contains(&work_dir), "Output should contain work dir: {}", s);
    assert!(s.contains("ARGS: -- arg with space  final"), "Output should contain args: {}", s);
    
    let _ = bat.wait();
}

#[test]
fn test_invocation_environment_forwarding() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _cleanup = CleanupGuard::new();
    
    let tmp_dir = "/tmp/bat_test_env";
    let _ = fs::remove_dir_all(tmp_dir);
    fs::create_dir_all(tmp_dir).unwrap();
    
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    std::env::set_var("TEST_FORWARD_VAR", "FORWARD_ME");
    
    let root = std::env::current_dir().unwrap();
    let bat_bin = root.join("target/debug/bat");
    
    let mut bat = Command::new(bat_bin)
        .args(&["-c", "echo $TEST_FORWARD_VAR"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start bat");
        
    let mut stdout = bat.stdout.take().unwrap();
    let mut output = Vec::new();
    std::io::copy(&mut stdout, &mut output).unwrap();
    let s = String::from_utf8_lossy(&output);
    
    assert!(s.contains("FORWARD_ME"), "Output should contain forwarded environment variable: {}", s);
    
    let _ = bat.wait();
}

#[test]
fn test_invocation_exit_code_forwarding() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _cleanup = CleanupGuard::new();
    
    let tmp_dir = "/tmp/bat_test_exit_code";
    let _ = fs::remove_dir_all(tmp_dir);
    fs::create_dir_all(tmp_dir).unwrap();
    std::env::set_var("BAT_RUNTIME_DIR", tmp_dir);
    
    let root = std::env::current_dir().unwrap();
    let bat_bin = root.join("target/debug/bat");
    
    // Test success (0)
    let status0 = Command::new(&bat_bin)
        .args(&["-c", "exit 0"])
        .status()
        .expect("Failed to run bat");
    assert_eq!(status0.code(), Some(0));
    
    // Test failure (42)
    let status42 = Command::new(&bat_bin)
        .args(&["-c", "exit 42"])
        .status()
        .expect("Failed to run bat");
    assert_eq!(status42.code(), Some(42));
}
