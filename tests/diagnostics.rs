use bat::spawn_and_wait_for_ready;
use std::process::Command;
use std::time::Duration;

#[test]
fn test_diagnostics_on_timeout() {
    let mut cmd = Command::new("sh");
    // Process that prints something to stdout and stderr then hangs
    cmd.args(&["-c", "echo 'HELLO_STDOUT'; echo 'HELLO_STDERR' >&2; sleep 10"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_millis(500));
    assert!(result.is_err());
    let err = result.err().unwrap();
    
    assert!(err.contains("Timed out waiting for readiness signal"));
    assert!(err.contains("--- STDOUT ---"));
    assert!(err.contains("HELLO_STDOUT"));
    assert!(err.contains("--- STDERR ---"));
    assert!(err.contains("HELLO_STDERR"));
}

#[test]
fn test_diagnostics_on_early_exit() {
    let mut cmd = Command::new("sh");
    // Process that prints something and exits with error
    cmd.args(&["-c", "echo 'BAD_STDOUT'; echo 'BAD_STDERR' >&2; exit 1"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(5));
    assert!(result.is_err());
    let err = result.err().unwrap();
    
    assert!(err.contains("Process exited without sending readiness signal"));
    assert!(err.contains("BAD_STDOUT"));
    assert!(err.contains("BAD_STDERR"));
}
