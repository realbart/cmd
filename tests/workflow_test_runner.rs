#![cfg(unix)]

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture {
    root: PathBuf,
    runner: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"));
        let runner = project.join("scripts/test-workflow.sh");
        assert!(runner.is_file(), "workflow test script is missing");

        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("workflow-runner-{}-{name}", std::process::id()));
        fs::create_dir(&root).expect("create isolated fixture");
        let bin = root.join("bin");
        fs::create_dir(&bin).expect("create fixture bin");
        Self::executable(
            &bin.join("timeout"),
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$TIMEOUT_LOG\"\nshift 2\nexec \"$@\"\n",
        );
        Self::executable(
            &bin.join("podman"),
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$PODMAN_LOG\"\nexit \"$PODMAN_STATUS\"\n",
        );
        Self { root, runner }
    }

    fn executable(path: &Path, contents: &str) {
        fs::write(path, contents).expect("write fixture executable");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .expect("make fixture executable");
    }

    fn run(&self, arguments: &[&str], podman_status: &str) -> Output {
        let mut paths = vec![self.root.join("bin")];
        paths.extend(env::split_paths(&env::var_os("PATH").expect("PATH is set")));
        Command::new("bash")
            .arg(&self.runner)
            .args(arguments)
            .env("PATH", env::join_paths(paths).expect("join fixture PATH"))
            .env("TIMEOUT_LOG", self.root.join("timeout.log"))
            .env("PODMAN_LOG", self.root.join("podman.log"))
            .env("PODMAN_STATUS", podman_status)
            .output()
            .expect("run workflow test script")
    }

    fn log(&self, name: &str) -> Vec<String> {
        fs::read_to_string(self.root.join(name))
            .expect("read fixture log")
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!("failed to remove {}: {error}", self.root.display());
            if !std::thread::panicking() {
                panic!("fixture cleanup failed");
            }
        }
    }
}

#[test]
fn runs_fixed_suite_with_bounded_container_isolation() {
    let fixture = Fixture::new("isolation");
    let output = fixture.run(&[], "0");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let timeout = fixture.log("timeout.log");
    assert_eq!(&timeout[..3], ["--kill-after=5s", "45s", "podman"]);

    let args = fixture.log("podman.log");
    for pair in [
        ["--pull", "never"],
        ["--timeout", "35"],
        ["--network", "none"],
        ["--workdir", "/workspace"],
        ["--entrypoint", "python3"],
    ] {
        assert!(
            args.windows(2).any(|window| window == pair),
            "missing {pair:?}"
        );
    }
    for value in [
        "--rm",
        "--userns=keep-id",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "/tmp:rw,nosuid,nodev,size=128m",
        "test_workflow_*.py",
    ] {
        assert!(args.iter().any(|arg| arg == value), "missing {value}");
    }
    let mount = format!("{}:/workspace:ro", env!("CARGO_MANIFEST_DIR"));
    assert!(
        args.iter().any(|arg| arg == &mount),
        "missing read-only project mount"
    );
}

#[test]
fn propagates_container_failure() {
    let fixture = Fixture::new("failure");
    assert_eq!(fixture.run(&[], "7").status.code(), Some(7));
}

#[test]
fn rejects_arguments_without_starting_a_container() {
    let fixture = Fixture::new("arguments");
    let output = fixture.run(&["--privileged"], "0");
    assert!(!output.status.success());
    assert!(!fixture.root.join("podman.log").exists());
}

#[test]
fn read_only_mount_probe_rejects_arguments() {
    let runner = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/test-workflow-boundary.sh");
    assert!(runner.is_file(), "read-only mount probe script is missing");
    let output = Command::new("bash")
        .arg(runner)
        .arg("--privileged")
        .output()
        .expect("run read-only mount probe");
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Usage:"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn invocation_harness_runs_the_executable_at_its_cargo_binary_path() {
    let fixture = Fixture::new("rust-candidate");
    let target = fixture.root.join("nested-target");
    let binary = target.join("debug/bat");
    let candidate = target.join("debug/bat.original");
    let marker = fixture.root.join("candidate-launched");
    let baseline = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("CARGO_TARGET_DIR", &target)
        .args([
            "test",
            "--locked",
            "--offline",
            "--test",
            "invocation",
            "--",
            "--exact",
            "exit_b_outside_batch_ends_the_interpreter_route",
        ])
        .output()
        .expect("run invocation test");
    assert!(
        baseline.status.success(),
        "{}",
        String::from_utf8_lossy(&baseline.stderr)
    );
    assert!(!marker.exists());
    let stderr = String::from_utf8(baseline.stderr).expect("cargo output is UTF-8");
    let harness = stderr
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("Running tests/invocation.rs (")
                .and_then(|line| line.strip_suffix(')'))
        })
        .expect("cargo reports the invocation harness");
    fs::rename(&binary, &candidate).expect("save isolated candidate");
    Fixture::executable(
        &binary,
        "#!/bin/sh\nprintf reached > \"$WORKFLOW_PROBE_MARKER\"\nexec \"$WORKFLOW_PROBE_CANDIDATE\" \"$@\"\n",
    );
    let wrapped = Command::new(harness)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("WORKFLOW_PROBE_MARKER", &marker)
        .env("WORKFLOW_PROBE_CANDIDATE", &candidate)
        .args(["--exact", "exit_b_outside_batch_ends_the_interpreter_route"])
        .output()
        .expect("run the already-built invocation harness");
    assert!(
        wrapped.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&wrapped.stdout),
        String::from_utf8_lossy(&wrapped.stderr)
    );
    assert!(
        marker.exists(),
        "wrapper intact: {}\nstdout:\n{}\nstderr:\n{}",
        fs::read(&binary)
            .expect("read isolated binary")
            .starts_with(b"#!"),
        String::from_utf8_lossy(&wrapped.stdout),
        String::from_utf8_lossy(&wrapped.stderr)
    );
    assert_eq!(fs::read(&marker).expect("read wrapper marker"), b"reached");
}
