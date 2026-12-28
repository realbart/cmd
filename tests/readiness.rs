use bat::spawn_and_wait_for_ready;
use std::process::Command;
use std::time::Duration;

#[test]
fn test_readiness_success() {
    let mut cmd = Command::new("sh");
    cmd.args(&["-c", "echo STARTED; sleep 1; echo READY; sleep 10"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(5));
    assert!(result.is_ok());
    let _child = result.unwrap();
}

#[test]
fn test_readiness_timeout() {
    let mut cmd = Command::new("sh");
    cmd.args(&["-c", "echo STARTED; sleep 10; echo READY"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(2));
    assert!(result.is_err());
    let err = result.err().unwrap();
    assert!(err.contains("Timed out waiting for readiness signal"));
}

#[test]
fn test_readiness_process_exits_early() {
    let mut cmd = Command::new("sh");
    cmd.args(&["-c", "echo STARTED; exit 1"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(5));
    assert!(result.is_err());
    let err = result.err().unwrap();
    assert!(err.contains("Process exited without sending readiness signal"));
}
