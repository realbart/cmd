//! Cargo rebuilds a missing generated command file without touching the workspace.

mod common;

use common::Running;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn build(target: &Path) {
    let mut command = Command::new(env!("CARGO"));
    command
        .args(["build", "--locked", "--offline", "--target-dir"])
        .arg(target)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_remove("CARGO_BUILD_TARGET")
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    let mut process = Running(command.spawn().expect("start isolated cargo build"));
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(status) = process.0.try_wait().expect("check cargo build") {
            assert!(status.success(), "cargo build failed: {status}");
            break;
        }
        assert!(Instant::now() < deadline, "cargo build timed out");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn cached_build_restores_a_missing_command_file() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("build-recovery-{}", std::process::id()));
    fs::create_dir(&root).expect("create isolated build directory");
    let target = root.join("target");
    let module = target.join("debug/dos/cmd.exe");
    let help = target.join("debug/dos/help.exe");
    let tree = target.join("debug/dos/tree.exe");
    let doskey = target.join("debug/dos/doskey.exe");
    let xcopy = target.join("debug/dos/xcopy.exe");

    build(&target);
    let before = fs::metadata(&module).unwrap().modified().unwrap();
    build(&target);
    assert_eq!(
        fs::metadata(&module).unwrap().modified().unwrap(),
        before,
        "cached build rewrote cmd.exe"
    );

    let executable = target.join("debug/bat");
    let built_before = fs::metadata(&executable).unwrap().modified().unwrap();
    build(&target);
    assert_eq!(
        fs::metadata(&executable).unwrap().modified().unwrap(),
        built_before,
        "unchanged build rebuilt bat"
    );

    fs::remove_file(&module).unwrap();
    build(&target);
    assert!(module.is_file(), "cached build did not restore cmd.exe");
    fs::remove_file(&help).unwrap();
    build(&target);
    assert!(help.is_file(), "cached build did not restore help.exe");
    fs::remove_file(&tree).unwrap();
    build(&target);
    assert!(tree.is_file(), "cached build did not restore tree.exe");
    fs::remove_file(&doskey).unwrap();
    build(&target);
    assert!(doskey.is_file(), "cached build did not restore doskey.exe");
    fs::remove_file(&xcopy).unwrap();
    build(&target);
    assert!(xcopy.is_file(), "cached build did not restore xcopy.exe");
    let obsolete = target.join("debug/dos/help.com");
    assert!(
        !obsolete.exists(),
        "a clean build installed obsolete help.com"
    );
    fs::write(&module, b"not a command file").unwrap();
    build(&target);
    let mut command = Command::new(executable);
    command
        .args(["-c", "echo packaged"])
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    let mut process = Running(command.spawn().expect("start rebuilt bat"));
    assert_eq!(process.exit_code(), Some(0));
    fs::remove_dir_all(root).expect("remove isolated build directory");
}
