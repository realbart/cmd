//! `PATH` in Windows form, and finding programs through it.

mod common;

use common::{bat, run_piped, Output};
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

/// A directory of this test's own with programs that print a variable:
/// `bin/tool` and `Sub/inner`.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("environment").join(name);
    // A previous run may have left it behind, or not.
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("bin")).unwrap();
    fs::create_dir_all(directory.join("Sub")).unwrap();
    // Links, as a script that was just written may still be busy.
    symlink("/usr/bin/printenv", directory.join("bin/tool")).unwrap();
    symlink("/usr/bin/printenv", directory.join("Sub/inner")).unwrap();
    directory
}

/// Runs lines in a session that starts in `directory` with `path` as `PATH`.
fn session(mounts: &[&str], directory: &Path, path: Option<&str>, lines: &str) -> Output {
    let mut command = bat(mounts);
    command.current_dir(directory).env_remove("PROMPT").env_remove("PATH");
    if let Some(path) = path {
        command.env("PATH", path);
    }
    run_piped(command, lines.as_bytes().to_vec())
}

fn printed(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The DOS directory as the session shows it, and its native form.
fn dos_directory() -> (String, String) {
    let output = session(&[], Path::new("/"), None, "echo %PATH%\n");
    let shown = printed(&output).trim_end().to_owned();
    assert!(shown.starts_with("A:\\") && !shown.contains(';'), "{shown}");
    let native = shown[2..].replace('\\', "/");
    (shown, native)
}

#[test]
fn path_is_shown_in_windows_form_behind_the_dos_directory() {
    let (dos, native) = dos_directory();
    let inherited = "/usr/bin:/bin:rel/dir:.";
    let output = session(&[], Path::new("/"), Some(inherited), "echo %PATH%\n");
    assert_eq!(printed(&output), format!("{dos};A:\\usr\\bin;A:\\bin;rel\\dir;.\n"));

    // A DOS directory that is there already keeps its place.
    let inherited = format!("/usr/bin:{native}");
    let output = session(&[], Path::new("/"), Some(&inherited), "echo %PATH%\n");
    assert_eq!(printed(&output), format!("A:\\usr\\bin;{dos}\n"));
}

#[test]
fn absolute_dos_directory_alias_keeps_its_existing_path_position() {
    let (shown, native) = dos_directory();
    let dos = Path::new(&native);
    let parent = dos.parent().unwrap();
    let name = dos.file_name().unwrap().to_str().unwrap();
    let relative_path = format!("/usr/bin:{name}");
    let output = session(&[], parent, Some(&relative_path), "echo %PATH%\nprintenv PATH\n");
    assert_eq!(
        printed(&output),
        format!("{shown};A:\\usr\\bin;{name}\n{native}:{relative_path}\n"),
        "{}",
        output.stderr
    );
    let output = session(&[], parent, Some(&relative_path), "cd /tmp\nprintenv PATH\n");
    assert_eq!(printed(&output), format!("{native}:{relative_path}\n"), "{}", output.stderr);

    let root = scratch("dos-alias");
    symlink(dos, root.join("dos-alias")).unwrap();
    let alias = root.join("dos-alias");
    let inherited = format!("/usr/bin:{}", alias.display());
    let shown_alias = format!("A:{}", alias.display().to_string().replace('/', "\\"));
    let output = session(&[], &root, Some(&inherited), "echo %PATH%\nprintenv PATH\n");
    assert_eq!(printed(&output), format!("A:\\usr\\bin;{shown_alias}\n{inherited}\n"), "{}", output.stderr);

    let inherited = "/usr/bin::/bin";
    let output = session(&[], dos, Some(inherited), "echo %PATH%\nprintenv PATH\n");
    assert_eq!(
        printed(&output),
        format!("{shown};A:\\usr\\bin;.;A:\\bin\n{native}:{inherited}\n"),
        "{}",
        output.stderr
    );
}

#[test]
fn programs_are_found_in_the_current_directory_and_then_path() {
    let root = scratch("lookup");
    fs::write(root.join("notes"), "").unwrap();
    let path = format!("{}:/usr/bin", root.join("bin").display());
    let lines = "set WORD=found\nTOOL WORD\nsub\\INNER WORD\ncd sub\nInner WORD\n";
    let output = session(&[], &root, Some(&path), lines);
    assert_eq!(printed(&output), "found\nfound\nfound\n", "{}", output.stderr);

    // The current directory comes before `PATH`.
    symlink("/usr/bin/true", root.join("tool")).unwrap();
    let output = session(&[], &root, Some(&path), "set WORD=found\ntool WORD\n");
    assert_eq!(printed(&output), "", "{}", output.stderr);

    let output = session(&[], &root, Some(&path), "notes\n");
    assert!(output.stderr.contains("Access is denied"), "{}", output.stderr);
    assert_eq!(output.status, 1);
    // `inner` is neither here nor on `PATH`.
    let output = session(&[], &root, Some(&path), "inner\n");
    assert!(output.stderr.contains("'inner' is not recognized"), "{}", output.stderr);
    assert_eq!(output.status, 9009 % 256);
}

#[test]
fn a_candidate_the_user_cannot_execute_does_not_hide_a_later_program() {
    let root = scratch("effective-access");
    let blocked = root.join("tool");
    fs::copy("/usr/bin/true", &blocked).unwrap();
    fs::set_permissions(&blocked, fs::Permissions::from_mode(0o641)).unwrap();
    let path = root.join("bin").display().to_string();
    let output = session(&[], &root, Some(&path), "set WORD=found\ntool WORD\n");
    assert_eq!(printed(&output), "found\n", "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
}

#[test]
fn programs_get_a_native_path() {
    let root = scratch("children");
    let bin = root.join("bin").display().to_string();
    let mount = format!("w={}", root.display());
    let inherited = format!("{bin}:/usr/bin");
    let output = session(&["-m", &mount], Path::new("/"), Some(&inherited), "tool PATH\n");
    let unchanged = printed(&output);
    assert!(unchanged.ends_with(&format!("/dos:{inherited}\n")), "{unchanged}{}", output.stderr);

    // A changed `PATH` is translated back, without regard to case.
    let lines = "set PATH=\"W:\\BIN\";q:\\none;;a:\\usr\\bin;rel\\dir\ntool PATH\n";
    let output = session(&["-m", &mount], Path::new("/"), Some(&inherited), lines);
    assert_eq!(printed(&output), format!("{bin}:/usr/bin:rel/dir\n"), "{}", output.stderr);
    assert!(output.stderr.contains("PATH"), "{}", output.stderr);
}

/// Without a mount that shows them, directories cannot be written in Windows
/// form. That is reported, and programs still inherit them.
#[test]
fn directories_that_no_drive_shows_are_reported_and_kept_for_programs() {
    let root = scratch("unshown");
    let bin = root.join("bin").display().to_string();
    let mount = format!("w={}", root.display());
    let mounts = ["-m", "a=", "-m", &mount];
    let inherited = format!("{bin}:/usr/bin");
    let output = session(&mounts, &root, Some(&inherited), "echo %PATH%\ntool PATH\n");
    let text = printed(&output);
    assert!(text.starts_with("W:\\bin\n"), "{text}{}", output.stderr);
    assert!(text.ends_with(&format!(":{inherited}\n")), "{text}");
    assert!(output.stderr.contains("PATH"), "{}", output.stderr);
    assert!(!output.stderr.contains("/usr/bin"), "{}", output.stderr);
}

#[test]
fn explicitly_resetting_path_does_not_restore_hidden_entries() {
    let root = scratch("reset");
    let bin = root.join("bin").display().to_string();
    let mount = format!("w={}", root.display());
    let inherited = format!("{bin}:/usr/bin");
    let output = session(
        &["-m", "a=", "-m", &mount],
        &root,
        Some(&inherited),
        "set PATH=%PATH%\ntool PATH\n",
    );
    assert_eq!(printed(&output), format!("{bin}\n"), "{}", output.stderr);
}

#[test]
fn relative_path_is_case_corrected_for_native_children() {
    let root = scratch("relative");
    let output = session(
        &[],
        &root,
        Some("/usr/bin"),
        "set PATH=.;BIN\nTOOL PATH\n",
    );
    assert_eq!(printed(&output), ".:bin\n", "{}", output.stderr);
}

#[test]
fn an_untranslatable_path_does_not_make_children_search_the_current_directory() {
    let root = scratch("invalid-child-path");
    symlink("/usr/bin/true", root.join("path-probe")).unwrap();
    let output = session(
        &[],
        &root,
        Some("/usr/bin"),
        "set PATH=Q:\\none\nA:\\usr\\bin\\sh -c \"path-probe && echo wrong\"\n",
    );
    assert_eq!(printed(&output), "", "{}", output.stderr);
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stderr.contains("PATH"), "{}", output.stderr);
}

#[test]
fn non_utf8_path_is_not_replaced_with_another_directory() {
    let root = scratch("non-utf8-path");
    let replacement = root.join("\u{fffd}");
    fs::create_dir(&replacement).unwrap();
    fs::write(replacement.join("Probe"), "").unwrap();
    fs::write(replacement.join("PROBE"), "").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&root).env("PATH", "/usr/bin").env_remove("PROMPT");
    let output = run_piped(command, b"set PATH=\xff\nprobe\n".to_vec());
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stderr.contains("PATH contains non-UTF-8"), "{}", output.stderr);
    assert!(!output.stderr.contains("differ only in case"), "{}", output.stderr);
}

#[test]
fn program_names_use_exact_case_or_report_ambiguity() {
    let root = scratch("collision");
    symlink("/usr/bin/true", root.join("Tool")).unwrap();
    symlink("/usr/bin/false", root.join("tool")).unwrap();
    let output = session(&[], &root, None, "Tool && echo exact\ntool || echo lower\n");
    assert_eq!(printed(&output), "exact\nlower\n", "{}", output.stderr);
    let output = session(&[], &root, None, "TOOL\n");
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("differ only in case"), "{}", output.stderr);
}
