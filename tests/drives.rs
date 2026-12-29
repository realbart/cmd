//! Drives, current directories and names that differ only in case, at the prompt.

mod common;

use common::{bat, run_piped, Output};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// A directory of this test's own, holding `Work/Sub` and `other`.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drives").join(name);
    // A previous run may have left it behind, or not.
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("Work/Sub")).unwrap();
    fs::create_dir_all(directory.join("other")).unwrap();
    directory
}

/// Runs lines in a session that has `root` as drive W: and starts there.
fn session(root: &Path, lines: &str) -> Output {
    let mount = format!("w={}", root.display());
    let mut command = bat(&["-m", &mount]);
    command.current_dir(root).env_remove("PROMPT");
    run_piped(command, lines.as_bytes().to_vec())
}

fn check_output(root: &Path, lines: &str, expected: &str) {
    let output = session(root, lines);
    let printed = String::from_utf8_lossy(&output.stdout);
    assert_eq!(printed, expected, "{lines:?}: {}", output.stderr);
}

fn check_failure(root: &Path, line: &str, message: &str) {
    let output = session(root, &format!("{line}\n"));
    assert_eq!(output.status, 1, "{line}");
    assert!(output.stderr.contains(message), "{line}: {}", output.stderr);
}

#[test]
fn each_drive_keeps_its_own_directory() {
    let root = scratch("per-drive");
    let a_form = format!("A:{}", root.display().to_string().replace('/', "\\"));
    check_output(
        &root,
        // The latest mount that shows the start directory is W:.
        "cd\ncd work\\sub\ncd A:\\tmp\ncd\ncd a:\na:\ncd\nw:\ncd\ncd \\\ncd\n",
        "W:\\\nW:\\Work\\Sub\nA:\\tmp\nA:\\tmp\nW:\\Work\\Sub\nW:\\\n",
    );
    check_output(
        &root,
        &format!("cd /d {a_form}\\other\ncd\ncd w:work\ncd w:\n"),
        &format!("{a_form}\\other\nW:\\Work\n"),
    );
}

#[test]
fn paths_stay_inside_the_drive_and_accept_quotes_and_slashes() {
    let root = scratch("dots");
    check_output(
        &root,
        "cd ..\\..\\Work/Sub\\.\ncd\ncd..\ncd\ncd \"\\other\"\ncd\n",
        "W:\\Work\\Sub\nW:\\Work\nW:\\other\n",
    );
}

#[test]
fn what_is_not_there_is_reported() {
    let root = scratch("errors");
    fs::write(root.join("file"), "").unwrap();
    check_failure(&root, "cd nowhere", "cannot find the path");
    check_failure(&root, "cd file", "directory name is invalid");
    check_failure(&root, "q:", "cannot find the drive");
    check_failure(&root, "cd q:\\", "cannot find the drive");
    check_failure(&root, "cd \\\\server\\share", "cannot find the path");
    check_failure(&root, "echo x>nowhere\\file", "cannot find the path");
}

#[test]
fn an_exact_name_wins_and_an_ambiguous_one_fails() {
    let root = scratch("case");
    fs::write(root.join("report.txt"), "lower\n").unwrap();
    fs::write(root.join("Report.txt"), "upper\n").unwrap();
    check_output(&root, "cat<report.txt\ncat<Report.txt\n", "lower\nupper\n");
    check_failure(&root, "cat<REPORT.TXT", "differ only in case");
    check_failure(&root, "echo x>REPORT.TXT", "differ only in case");
    assert_eq!(fs::read_to_string(root.join("report.txt")).unwrap(), "lower\n");
}

#[test]
fn an_unreadable_directory_does_not_create_a_case_collision() {
    let root = scratch("unreadable");
    let locked = root.join("locked");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("Report.txt"), "original\n").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::read_dir(&locked).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let create = session(&root, "echo wrong>locked\\report.txt\n");
    let lookup = session(&root, "cat<locked\\REPORT.TXT\n");
    let exact = session(&root, "echo exact>locked\\Report.txt\n");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();

    assert_eq!(create.status, 1, "{}", create.stderr);
    assert_eq!(lookup.status, 1, "{}", lookup.stderr);
    assert!(create.stderr.contains("denied"), "{}", create.stderr);
    assert!(lookup.stderr.contains("denied"), "{}", lookup.stderr);
    assert!(!locked.join("report.txt").exists());
    assert_eq!(exact.status, 0, "{}", exact.stderr);
    assert_eq!(fs::read_to_string(locked.join("Report.txt")).unwrap(), "exact\n");
}

#[test]
fn a_start_directory_without_a_drive_is_reported_and_replaced() {
    let root = scratch("unmapped");
    let mount = format!("w={}", root.join("Work").display());
    let mut command = bat(&["-m", "a=", "-m", &mount]);
    command.current_dir(root.join("other")).env_remove("PROMPT").env("HOME", "/");
    let output = run_piped(command, b"cd\n".to_vec());
    assert_eq!(output.stdout, b"W:\\\n", "{}", output.stderr);
    assert!(output.stderr.contains("not on any drive"), "{}", output.stderr);
}
