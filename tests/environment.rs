//! `PATH` in Windows form, and finding programs through it.

mod common;

use common::{bat, run_piped, Output};
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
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

#[cfg(target_os = "linux")]
#[test]
fn linux_path_does_not_escape_colons_in_directory_names() {
    let root = scratch("native-colon-path");
    let directory = root.join("a:b");
    fs::create_dir(&directory).unwrap();
    let program = directory.join("bat-path-probe");
    symlink("/usr/bin/printenv", &program).unwrap();
    let alias = root.join("alias");
    symlink(&directory, &alias).unwrap();

    let mut direct = std::process::Command::new(&program);
    direct.arg("BAT_PATH_PROBE").env("BAT_PATH_PROBE", "found");
    let output = run_piped(direct, Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"found\n"[..]), "{}", output.stderr);

    let path = directory.to_str().unwrap();
    for candidate in [
        path.to_owned(),
        format!("\"{path}\""),
        path.replace(':', "\\:"),
        path.replace(':', "^:"),
    ] {
        let error = std::process::Command::new("bat-path-probe")
            .current_dir(&root)
            .env("PATH", &candidate)
            .output()
            .expect_err("native PATH lookup must not find the colon-containing directory");
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{candidate:?}");

        let mut command = std::process::Command::new("/bin/sh");
        command.args(["-c", "bat-path-probe BAT_PATH_PROBE"]);
        command.current_dir(&root).env("PATH", &candidate).env("BAT_PATH_PROBE", "found");
        let output = run_piped(command, Vec::new());
        assert_eq!(output.status, 127, "{candidate:?}: {}", output.stderr);
        assert!(output.stdout.is_empty(), "{candidate:?}: {:?}", output.stdout);
    }

    let mut command = std::process::Command::new("/bin/sh");
    command.args(["-c", "bat-path-probe BAT_PATH_PROBE"]);
    command.current_dir(&root).env("PATH", &alias).env("BAT_PATH_PROBE", "found");
    let output = run_piped(command, Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"found\n"[..]), "{}", output.stderr);

    let mut command = std::process::Command::new("bat-path-probe");
    command
        .arg("BAT_PATH_PROBE")
        .current_dir(&root)
        .env("PATH", &alias)
        .env("BAT_PATH_PROBE", "found");
    let output = run_piped(command, Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"found\n"[..]), "{}", output.stderr);
}

#[test]
fn individual_environment_paths_are_shown_but_native_values_are_preserved() {
    let root = scratch("individual-environment-paths");
    symlink("/usr", root.join("alias")).unwrap();
    let (_, dos) = dos_directory();
    let root_mount = format!("w={}", root.display());
    let dos_mount = format!("q={dos}");
    let mut command = bat(&["-m", "a=", "-m", &root_mount, "-m", &dos_mount]);
    let home = root.join("missing home");
    let alias = root.join("alias/missing");
    let non_utf8 = OsString::from_vec(b"/non-utf8-\xff".to_vec());
    command
        .current_dir(&root)
        .env_remove("PROMPT")
        .env("PATH", root.join("bin"))
        .env("HOME", &home)
        .env("BAT_UNKNOWN", &alias)
        .env("BAT_TRAILING", format!("{}/", alias.display()))
        .env("BAT_PARENT", root.join("alias/../missing"))
        .env("BAT_DOT", root.join("alias/."))
        .env("BAT_UNMAPPED", "/not-mapped")
        .env("BAT_OPAQUE", "/run/example:0:1")
        .env("BAT_RELATIVE", "relative/file")
        .env("BAT_NON_UTF8", &non_utf8);
    let lines = b"echo [%HOME%]\necho [%BAT_UNKNOWN%]\necho [%BAT_TRAILING%]\n\
        echo [%BAT_PARENT%]\necho [%BAT_DOT%]\necho [%BAT_UNMAPPED%]\n\
        echo [%BAT_OPAQUE%]\necho [%BAT_RELATIVE%]\necho [%BAT_NON_UTF8%]\n\
        tool HOME\ntool BAT_UNKNOWN\ntool BAT_UNMAPPED\ntool BAT_NON_UTF8\n";
    let output = run_piped(command, lines.to_vec());
    let mut expected = b"[W:\\missing home]\n[W:\\alias\\missing]\n[W:\\alias\\missing\\]\n".to_vec();
    expected.extend_from_slice(format!("[{}]\n", root.join("alias/../missing").display()).as_bytes());
    expected.extend_from_slice(format!("[{}]\n", root.join("alias/.").display()).as_bytes());
    expected.extend_from_slice(b"[/not-mapped]\n[/run/example:0:1]\n[relative/file]\n[/non-utf8-\xff]\n");
    expected.extend_from_slice(format!("{}\n{}\n/not-mapped\n", home.display(), alias.display()).as_bytes());
    expected.extend_from_slice(b"/non-utf8-\xff\n");
    assert_eq!(output.stdout, expected, "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");

}

#[test]
fn imported_path_lists_are_shown_without_changing_native_values() {
    let root = scratch("imported-environment-path-lists");
    symlink("/usr", root.join("alias")).unwrap();
    let (_, dos) = dos_directory();
    let root_mount = format!("w={}", root.display());
    let nested_mount = format!("x={}", root.join("Sub").display());
    let dos_mount = format!("q={dos}");
    let mut command = bat(&["-m", "a=", "-m", &root_mount, "-m", &nested_mount, "-m", &dos_mount]);
    let list = format!(
        "{}:{}:/not-mapped:{}:{}/",
        root.join("bin").display(),
        root.join("Sub/missing").display(),
        root.join("alias/../missing").display(),
        root.join("bin").display()
    );
    let empty = format!("{}::{}", root.join("bin").display(), root.join("Sub").display());
    let mixed = format!("{}:relative", root.join("bin").display());
    let semicolon = format!("{}:{}", root.join("semi;colon").display(), root.join("bin").display());
    let mut non_utf8 = format!("{}:/invalid-", root.join("bin").display()).into_bytes();
    non_utf8.push(0xff);
    let non_utf8 = OsString::from_vec(non_utf8);
    command
        .current_dir(&root)
        .env_remove("PROMPT")
        .env("PATH", root.join("bin"))
        .env("HOME", &root)
        .env("BAT_LIST", &list)
        .env("BAT_EMPTY", &empty)
        .env("BAT_MIXED", &mixed)
        .env("BAT_URL", "https://example.test/one:/outside")
        .env("BAT_UNMAPPED_LIST", "/outside-one:/outside-two")
        .env("BAT_SEMICOLON", &semicolon)
        .env("BAT_NON_UTF8_LIST", &non_utf8);
    let lines = b"echo [%BAT_LIST%]\ntool BAT_LIST\n\
        echo [%BAT_EMPTY%]\necho [%BAT_MIXED%]\necho [%BAT_URL%]\n\
        echo [%BAT_UNMAPPED_LIST%]\necho [%BAT_SEMICOLON%]\n\
        echo [%BAT_NON_UTF8_LIST%]\ntool BAT_NON_UTF8_LIST\n";
    let output = run_piped(command, lines.to_vec());
    let mut expected = format!(
        "[W:\\bin;X:\\missing;/not-mapped;{};W:\\bin\\]\n{list}\n\
         [{empty}]\n[{mixed}]\n[https://example.test/one:/outside]\n\
         [/outside-one;/outside-two]\n[{semicolon}]\n[",
        root.join("alias/../missing").display()
    )
    .into_bytes();
    expected.extend_from_slice(non_utf8.as_bytes());
    expected.extend_from_slice(b"]\n");
    expected.extend_from_slice(non_utf8.as_bytes());
    expected.extend_from_slice(b"\n");
    assert_eq!(output.stdout, expected, "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");

    let semicolon_mount = format!("v:\\semi;virtual={}", root.join("Sub").display());
    let list = format!("{}:{}", root.join("bin").display(), root.join("Sub/missing").display());
    let mut command = bat(&["-m", &root_mount, "-m", &semicolon_mount]);
    command.current_dir(&root).env_remove("PROMPT").env("BAT_LIST", &list);
    let output = run_piped(command, b"echo [%BAT_LIST%]\n".to_vec());
    assert_eq!(printed(&output), format!("[{list}]\n"), "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");
}

#[test]
fn changed_individual_paths_are_translated_for_native_programs() {
    let root = scratch("changed-environment-paths");
    let mount = format!("w={}", root.display());
    let mut command = bat(&["-m", &mount]);
    command
        .current_dir(&root)
        .env_remove("PROMPT")
        .env("PATH", "/usr/bin")
        .env("HOME", root.join("Sub"));
    let lines = b"echo %USERPROFILE%\nprintenv USERPROFILE\n\
        set BAT_NEW=w:\\sUB\\missing\necho %BAT_NEW%\nprintenv BAT_NEW\n\
        set BAT_NEW=W:\\Sub\\\nprintenv BAT_NEW\n\
        set BAT_UNMAPPED=Q:\\missing\nprintenv BAT_UNMAPPED\n\
        set BAT_RELATIVE=W:relative\nprintenv BAT_RELATIVE\n\
        set BAT_DOT=W:\\Sub\\..\\other\nprintenv BAT_DOT\n\
        set BAT_BYTES=W:\\invalid-\xff\nprintenv BAT_BYTES\n";
    let output = run_piped(command, lines.to_vec());
    let mut expected = format!(
        "W:\\Sub\n{}\nw:\\sUB\\missing\n{}\n{}/\n\
         Q:\\missing\nW:relative\nW:\\Sub\\..\\other\n",
        root.join("Sub").display(),
        root.join("Sub/missing").display(),
        root.join("Sub").display()
    )
    .into_bytes();
    expected.extend_from_slice(b"W:\\invalid-\xff\n");
    assert_eq!(output.stdout, expected, "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");

    let overlay = format!("w:\\Sub={}", root.join("bin").display());
    let output = session(
        &["-m", &mount, "-m", &overlay],
        &root,
        Some("/usr/bin"),
        "set BAT_NEW=w:\\sUB\\missing\nprintenv BAT_NEW\n",
    );
    assert_eq!(printed(&output), format!("{}\n", root.join("bin/missing").display()), "{}", output.stderr);
}

#[test]
fn changed_path_lists_are_translated_without_losing_entries() {
    let root = scratch("changed-environment-path-lists");
    let mount = format!("w={}", root.display());
    let imported = format!("{}:/native-outside", root.join("bin").display());
    let mut command = bat(&["-m", &mount]);
    command
        .current_dir(&root)
        .env_remove("PROMPT")
        .env("PATH", "/usr/bin")
        .env("BAT_IMPORTED", &imported);
    let lines = b"echo %BAT_IMPORTED%\nprintenv BAT_IMPORTED\n\
        set BAT_IMPORTED=%BAT_IMPORTED%\nprintenv BAT_IMPORTED\n\
        set BAT_LIST=w:\\sUB\\missing;/native-outside;W:\\bin\\\n\
        echo %BAT_LIST%\nprintenv BAT_LIST\n\
        set BAT_UNMAPPED=W:\\bin;Q:\\missing\nprintenv BAT_UNMAPPED\n\
        set BAT_COLON=W:\\bin;/native:ambiguous\nprintenv BAT_COLON\n\
        set BAT_EMPTY=W:\\bin;;W:\\Sub\nprintenv BAT_EMPTY\n\
        set BAT_RELATIVE=W:\\bin;relative\nprintenv BAT_RELATIVE\n\
        set BAT_DOT=W:\\Sub\\..\\other;W:\\bin\nprintenv BAT_DOT\n\
        set BAT_BYTES=W:\\bin;W:\\invalid-\xff\nprintenv BAT_BYTES\n";
    let output = run_piped(command, lines.to_vec());
    let mut expected = format!(
        "W:\\bin;A:\\native-outside\n{imported}\n{imported}\n\
         w:\\sUB\\missing;/native-outside;W:\\bin\\\n{}:/native-outside:{}/\n\
         W:\\bin;Q:\\missing\nW:\\bin;/native:ambiguous\n\
         W:\\bin;;W:\\Sub\nW:\\bin;relative\nW:\\Sub\\..\\other;W:\\bin\n",
        root.join("Sub/missing").display(),
        root.join("bin").display()
    )
    .into_bytes();
    expected.extend_from_slice(b"W:\\bin;W:\\invalid-\xff\n");
    assert_eq!(output.stdout, expected, "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");

    let colon_directory = root.join("native:mount");
    fs::create_dir(&colon_directory).unwrap();
    let colon_mount = format!("x={}", colon_directory.display());
    let output = session(
        &["-m", &mount, "-m", &colon_mount],
        &root,
        Some("/usr/bin"),
        "set BAT_LIST=W:\\bin;X:\\missing\nprintenv BAT_LIST\n",
    );
    assert_eq!(printed(&output), "W:\\bin;X:\\missing\n", "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");
}

#[test]
fn path_list_collisions_fail_only_when_the_list_can_be_translated() {
    let root = scratch("ambiguous-environment-path-lists");
    fs::create_dir(root.join("sub")).unwrap();
    let mount = format!("w={}", root.display());
    let exact = session(
        &["-m", &mount],
        &root,
        Some("/usr/bin"),
        "set BAT_LIST=W:\\Sub\\missing;W:\\bin\nprintenv BAT_LIST\n",
    );
    assert_eq!(
        printed(&exact),
        format!("{}:{}\n", root.join("Sub/missing").display(), root.join("bin").display()),
        "{}",
        exact.stderr
    );
    let untouched = session(
        &["-m", &mount],
        &root,
        Some("/usr/bin"),
        "set BAT_LIST=W:\\sUB\\missing;Q:\\missing\nprintenv BAT_LIST\n\
         set BAT_LIST=Q:\\missing;W:\\sUB\\missing\nprintenv BAT_LIST\n\
         set BAT_LIST=W:\\sUB\\missing;relative\nprintenv BAT_LIST\n",
    );
    assert_eq!(
        printed(&untouched),
        "W:\\sUB\\missing;Q:\\missing\nQ:\\missing;W:\\sUB\\missing\nW:\\sUB\\missing;relative\n",
        "{}",
        untouched.stderr
    );
    assert_eq!(untouched.status, 0, "{}", untouched.stderr);
    assert_eq!(untouched.stderr, "");

    let ambiguous = session(
        &["-m", &mount],
        &root,
        Some("/usr/bin"),
        "set BAT_LIST=W:\\sUB\\missing;W:\\bin\nprintenv BAT_LIST\n",
    );
    assert_eq!(ambiguous.status, 1, "{}", ambiguous.stderr);
    assert!(ambiguous.stdout.is_empty(), "{:?}", ambiguous.stdout);
    assert!(ambiguous.stderr.contains("ambiguous"), "{}", ambiguous.stderr);
    assert!(!ambiguous.stderr.contains("sUB"), "{}", ambiguous.stderr);
}

#[test]
fn ambiguous_changed_environment_path_does_not_start_a_native_program() {
    let root = scratch("ambiguous-environment-path");
    fs::create_dir(root.join("sub")).unwrap();
    let mount = format!("w={}", root.display());
    let exact = session(
        &["-m", &mount],
        &root,
        Some("/usr/bin"),
        "set BAT_PATH=W:\\Sub\\missing\nprintenv BAT_PATH\n",
    );
    assert_eq!(printed(&exact), format!("{}\n", root.join("Sub/missing").display()), "{}", exact.stderr);
    let output = session(
        &["-m", &mount],
        &root,
        Some("/usr/bin"),
        "set BAT_PATH=W:\\sUB\\missing\nprintenv BAT_PATH\n",
    );
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.contains("ambiguous"), "{}", output.stderr);
    assert!(!output.stderr.contains("sUB"), "{}", output.stderr);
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
fn native_child_receives_startup_path_and_respects_later_edits() {
    let (_, dos) = dos_directory();
    let command = "A:\\usr\\bin\\printenv PATH\n";
    let already_present = format!("/usr/bin:{dos}");
    for (inherited, expected) in [
        (None, dos.clone()),
        (Some(""), format!("{dos}:")),
        (Some("/usr/bin"), format!("{dos}:/usr/bin")),
        (Some(already_present.as_str()), already_present.clone()),
    ] {
        let output = session(&[], Path::new("/"), inherited, command);
        assert_eq!(output.status, 0, "{inherited:?}: {}", output.stderr);
        assert_eq!(printed(&output), format!("{expected}\n"), "{inherited:?}");
    }

    let changed = session(
        &[],
        Path::new("/"),
        Some("/usr/bin"),
        "set PATH=A:\\usr\\bin\nA:\\usr\\bin\\printenv PATH\n",
    );
    assert_eq!(changed.status, 0, "{}", changed.stderr);
    assert_eq!(printed(&changed), "/usr/bin\n");
    let deleted = session(
        &[],
        Path::new("/"),
        Some("/usr/bin"),
        "set PATH=\nA:\\usr\\bin\\printenv PATH\n",
    );
    assert_eq!(deleted.status, 1, "{}", deleted.stderr);
    assert!(deleted.stdout.is_empty(), "{:?}", deleted.stdout);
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
fn unrepresentable_dos_alias_keeps_dos_visible_without_changing_native_path() {
    let (shown, native) = dos_directory();
    let root = scratch("unrepresentable-dos-alias");
    let hidden = root.join("dos;alias");
    let visible = root.join("dos-alias");
    symlink(&native, &hidden).unwrap();
    symlink(&native, &visible).unwrap();

    let inherited = format!("/usr/bin:{}", hidden.display());
    let output = session(&[], &root, Some(&inherited), "echo %PATH%\nprintenv PATH\n");
    assert_eq!(
        printed(&output),
        format!("{shown};A:\\usr\\bin\n{inherited}\n"),
        "{}",
        output.stderr
    );
    assert!(output.stderr.contains("1 PATH entries cannot be represented"), "{}", output.stderr);

    let inherited = format!("/usr/bin:{}:{}", hidden.display(), visible.display());
    let shown_alias = format!("A:{}", visible.display().to_string().replace('/', "\\"));
    let output = session(&[], &root, Some(&inherited), "echo %PATH%\nprintenv PATH\n");
    assert_eq!(
        printed(&output),
        format!("A:\\usr\\bin;{shown_alias}\n{inherited}\n"),
        "{}",
        output.stderr
    );

    let dos_mount = format!("w={native}");
    let bin_mount = format!("x={}", root.join("bin").display());
    let mounts = ["-m", "a=", "-m", &dos_mount, "-m", &bin_mount];
    let inherited = format!("/usr/bin:{}", visible.display());
    let output = session(&mounts, &root, Some(&inherited), "echo %PATH%\nx:\\tool PATH\n");
    assert_eq!(printed(&output), format!("W:\\\n{inherited}\n"), "{}", output.stderr);
    assert!(output.stderr.contains("2 PATH entries cannot be represented"), "{}", output.stderr);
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
fn executable_text_with_exe_extension_gets_session_environment_and_arguments() {
    let root = scratch("executable-text");
    let program = root.join("bin/text tool.exe");
    fs::write(
        &program,
        b"printf '<%s>|<%s>|<%s>\\n' \"$1\" \"$2\" \"$BAT_PROBE\"\nexit 23\n",
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let output = session(
        &[],
        &root,
        Some("/usr/bin"),
        "set BAT_PROBE=from-session\n\"bin\\text tool.exe\" \"a b\" \"$(touch sentinel)\"\n",
    );
    assert_eq!(output.status, 23, "{}", output.stderr);
    assert_eq!(printed(&output), "<a b>|<$(touch sentinel)>|<from-session>\n");
    assert!(!root.join("sentinel").exists());
}

#[test]
fn executable_text_reads_child_input_before_the_prompt_resumes() {
    let root = scratch("executable-text-input");
    let program = root.join("bin/text-reader");
    fs::write(&program, b"IFS= read -r line\nprintf 'input:%s\\n' \"$line\"\nexit 7\n").unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin", root.join("bin").display());
    let output = session(&[], &root, Some(&path), "text-reader\npayload\necho later\n");
    assert_eq!(output.status, 7, "{}", output.stderr);
    assert_eq!(printed(&output), "input:payload\nlater\n");
}

#[test]
fn executable_text_terminated_by_a_signal_reports_its_status() {
    let root = scratch("executable-text-signal");
    let program = root.join("bin/text-signal");
    fs::write(&program, b"kill -TERM $$\n").unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin", root.join("bin").display());
    let output = session(&[], &root, Some(&path), "text-signal\n");
    assert_eq!(output.status, 128 + libc::SIGTERM, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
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
fn non_directory_path_entries_do_not_hide_later_programs() {
    let root = scratch("non-directory-search");
    let file = root.join("not-directory");
    let link = root.join("file-link");
    fs::write(&file, "").unwrap();
    symlink(&file, &link).unwrap();
    let path = format!("{}:{}:{}", file.display(), link.display(), root.join("bin").display());
    let output = session(&[], &root, Some(&path), "set WORD=found\ntool WORD\n");
    assert_eq!(printed(&output), "found\n", "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);

    let explicit = session(&[], &root, Some(&path), "not-directory\\tool\n");
    assert_eq!(explicit.status, 1, "{}", explicit.stderr);
    assert!(explicit.stdout.is_empty());
    assert!(explicit.stderr.to_lowercase().contains("not a directory"), "{}", explicit.stderr);

    let collision = root.join("collision");
    fs::create_dir(&collision).unwrap();
    symlink("/usr/bin/true", collision.join("Tool")).unwrap();
    symlink("/usr/bin/true", collision.join("tool")).unwrap();
    let path = format!("{}:{}:{}", file.display(), collision.display(), root.join("bin").display());
    let output = session(&[], &root, Some(&path), "TOOL WORD\n");
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("differ only in case"), "{}", output.stderr);
}

#[test]
fn programs_get_a_native_path() {
    let root = scratch("children");
    let bin = root.join("bin").display().to_string();
    let mount = format!("w={}", root.display());
    let inherited = format!("{bin}:/usr/bin");
    let (_, dos) = dos_directory();
    let output = session(&["-m", &mount], Path::new("/"), Some(&inherited), "tool PATH\n");
    let unchanged = printed(&output);
    assert_eq!(unchanged, format!("{dos}:{inherited}\n"), "{}", output.stderr);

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
    assert!(text.ends_with(&format!("\n{inherited}\n")), "{text}");
    assert!(output.stderr.contains("PATH"), "{}", output.stderr);
    assert!(!output.stderr.contains("/usr/bin"), "{}", output.stderr);
}

#[test]
fn startup_native_path_preserves_empty_entries_and_case_distinct_values() {
    let root = scratch("unchanged-native-path");
    let command = "A:\\usr\\bin\\printenv PATH\n";
    let (_, dos) = dos_directory();

    let absent = session(&[], &root, None, command);
    assert_eq!(absent.status, 0, "{}", absent.stderr);
    assert_eq!(absent.stdout, format!("{dos}\n").as_bytes());

    let empty = session(&[], &root, Some(""), command);
    assert_eq!(empty.status, 0, "{}", empty.stderr);
    assert_eq!(empty.stdout, format!("{dos}:\n").as_bytes());

    let mut command = bat(&[]);
    command.current_dir(&root).env_remove("PROMPT").env("PATH", "/usr/bin").env("PaTh", "kept");
    let output = run_piped(command, b"A:\\usr\\bin\\printenv PATH\nA:\\usr\\bin\\printenv PaTh\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{dos}:/usr/bin\nkept\n").as_bytes());

    let mut command = bat(&[]);
    command.current_dir(&root).env_remove("PROMPT").env("PATH", "/usr/bin").env("PaTh", "kept");
    let lines = b"set path=A:\\usr\\bin\nA:\\usr\\bin\\printenv PATH\nA:\\usr\\bin\\printenv PaTh\n";
    let output = run_piped(command, lines.to_vec());
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert_eq!(output.stdout, b"/usr/bin\n");

    let native = OsString::from_vec(b"/invalid-\xff:/usr/bin".to_vec());
    let mut command = bat(&[]);
    command.current_dir(&root).env_remove("PROMPT").env("PATH", &native);
    let output = run_piped(command, b"A:\\usr\\bin\\printenv PATH\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, [dos.as_bytes(), b":/invalid-\xff:/usr/bin\n"].concat());
    assert!(output.stderr.contains("1 PATH entries cannot be represented"), "{}", output.stderr);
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
