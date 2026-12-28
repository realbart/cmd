use bat::spawn_and_wait_for_ready;
use std::process::Command;
use std::time::Duration;
use std::fs;
use std::thread;

#[test]
fn test_cleanup_reaps_process_tree() {
    let tmp_file = "/tmp/bat_test_cleanup_tree";
    let _ = fs::remove_file(tmp_file);
    
    let mut cmd = Command::new("sh");
    // Spawn a background process that sleeps then writes to a file.
    // The main process writes READY then sleeps.
    cmd.args(&["-c", &format!("echo READY; (sleep 2; echo 'STILL_ALIVE' > {}) & sleep 10", tmp_file)]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(5));
    assert!(result.is_ok());
    
    {
        let _guard = result.unwrap();
        // Drop the guard. It should SIGTERM the whole group.
    }
    
    // Wait enough time for the background process to have written if it were alive.
    thread::sleep(Duration::from_secs(3));
    
    assert!(!fs::metadata(tmp_file).is_ok(), "Background process in tree was not reaped!");
}

#[test]
fn test_cleanup_timeout_to_sigkill() {
    // This test is harder to verify but we can check if it at least doesn't hang.
    let mut cmd = Command::new("sh");
    // A process that ignores SIGTERM (15)
    cmd.args(&["-c", "trap '' 15; echo READY; sleep 20"]);
    
    let result = spawn_and_wait_for_ready(cmd, "READY", Duration::from_secs(5));
    assert!(result.is_ok());
    
    let start = std::time::Instant::now();
    {
        let _guard = result.unwrap();
        // Drop. It should send SIGTERM, wait 2s (as configured in spawn_and_wait_for_ready),
        // then send SIGKILL.
    }
    let elapsed = start.elapsed();
    
    assert!(elapsed >= Duration::from_secs(2), "Cleanup should have waited for timeout since SIGTERM was ignored. Elapsed: {:?}", elapsed);
    assert!(elapsed < Duration::from_secs(5), "Cleanup should have finished after SIGKILL. Elapsed: {:?}", elapsed);
}
