//! The mount table of a new session: defaults, configuration files and `-m`.

mod common;

use bat::mappings::{Home, MountTable};
use common::Running;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A directory of this test's own, holding `home/work` and `data`.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mappings").join(name);
    // A previous run may have left it behind, or not.
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("home/work")).unwrap();
    fs::create_dir_all(directory.join("data")).unwrap();
    directory
}

fn write_config(file: &Path, text: &str, mode: u32) {
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(mode)).unwrap();
}

/// The mounts in order, with native paths relative to `root`.
fn listed(table: &MountTable, root: &Path) -> Vec<String> {
    table
        .mounts()
        .iter()
        .map(|mount| {
            let native = mount.native.as_deref().map(|path| {
                path.strip_prefix(root).unwrap_or(path).display().to_string()
            });
            format!("{}={}", mount.location, native.unwrap_or_default())
        })
        .collect()
}

#[test]
fn a_fresh_start_shows_the_root_as_drive_a() {
    assert_eq!(listed(&MountTable::default(), Path::new("/nowhere")), ["A:\\=/"]);
}

#[test]
fn later_sources_override_per_mount_point_and_become_the_latest() {
    let root = scratch("override");
    let home = Home(Some(root.join("home")));
    let file = root.join("config.ini");
    write_config(
        &file,
        "\u{feff}; comment\r\n[Mounts]\r\n c:\\ = data \r\nH:\\=~\r\nW:\\Work=~/work\r\nA:\\=\r\n",
        0o600,
    );

    let mut table = MountTable::default();
    table.apply_user_file(&file, &home).unwrap();
    let option = format!("C={}", root.join("home").display());
    table.apply_options(&[option], &home).unwrap();

    assert_eq!(
        listed(&table, &root),
        ["H:\\=home", "W:\\Work=home/work", "A:\\=", "C:\\=home"]
    );
}

#[test]
fn native_paths_are_shown_through_the_latest_mount_that_is_not_hidden() {
    let shown = |options: &[&str], native: &str| {
        let mut table = MountTable::default();
        table.apply_options(options, &Home(None)).unwrap();
        table.windows_path(Path::new(native))
    };
    let path = |text: &str| Some(text.to_owned());
    assert_eq!(shown(&[], "/"), path("A:\\"));
    assert_eq!(shown(&[], "/usr/bin/"), path("A:\\usr\\bin"));
    assert_eq!(shown(&["h=/usr"], "/usr"), path("H:\\"));
    assert_eq!(shown(&["h=/usr"], "/usr/bin"), path("H:\\bin"));
    // A:\usr shows something else, so /usr is no longer reachable through A:.
    assert_eq!(shown(&["A:\\usr=/tmp"], "/usr/bin"), None);
    assert_eq!(shown(&["A:\\usr=/tmp"], "/tmp/x"), path("A:\\usr\\x"));
    assert_eq!(shown(&["A:\\usr="], "/usr"), None);
    // Windows cannot write these names.
    assert_eq!(shown(&[], "/tmp/a:b"), None);
    assert_eq!(shown(&[], "/tmp/a\\b"), None);
    assert_eq!(shown(&["A="], "/tmp"), None);
}

#[test]
fn parent_components_in_mount_roots_use_the_real_directory() {
    let root = scratch("parent-mount");
    let with_parent = root.join("data/../home");
    let mut table = MountTable::default();
    table.apply_options(&[format!("C={}", with_parent.display())], &Home(None)).unwrap();
    assert_eq!(table.windows_path(&root.join("home/work")), Some("C:\\work".to_owned()));

    let file = root.join("config.ini");
    write_config(&file, "[mounts]\nD:\\=data/../home\n", 0o600);
    table.apply_user_file(&file, &Home(None)).unwrap();
    assert_eq!(table.windows_path(&root.join("home/work")), Some("D:\\work".to_owned()));
}

#[test]
fn parent_components_follow_symlinks_before_resolving_the_parent() {
    let root = scratch("parent-symlink");
    fs::create_dir_all(root.join("data/inner")).unwrap();
    fs::create_dir(root.join("data/destination")).unwrap();
    std::os::unix::fs::symlink(root.join("data/inner"), root.join("link")).unwrap();
    let through_link = root.join("link/../destination");
    let mut table = MountTable::default();
    table.apply_options(&[format!("C={}", through_link.display())], &Home(None)).unwrap();
    assert_eq!(table.windows_path(&root.join("data/destination")), Some("C:\\".to_owned()));
    assert_eq!(
        table.mounts().last().unwrap().native.as_deref(),
        Some(root.join("data/destination").as_path())
    );

    let link = root.join("link");
    table.apply_options(&[format!("D={}", link.display())], &Home(None)).unwrap();
    assert_eq!(table.mounts().last().unwrap().native.as_deref(), Some(link.as_path()));
}

#[test]
fn a_missing_file_is_no_error() {
    let mut table = MountTable::default();
    table.apply_user_file(Path::new("/no/such/config.ini"), &Home(None)).unwrap();
    assert_eq!(table.mounts().len(), 1);
}

#[test]
fn a_symlink_to_a_regular_configuration_is_read() {
    let root = scratch("config-symlink");
    let target = root.join("settings.ini");
    let link = root.join("config.ini");
    write_config(&target, "[mounts]\nC:\\=/\n", 0o600);
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut table = MountTable::default();
    table.apply_user_file(&link, &Home(None)).unwrap();
    assert_eq!(table.windows_path(Path::new("/")), Some("C:\\".to_owned()));
}

#[test]
fn a_bad_file_is_reported_with_its_line() {
    let root = scratch("bad");
    let file = root.join("config.ini");
    for (text, line, problem) in [
        ("[mounts]\nC:\\=/no/such/directory\n", 2, "not a directory"),
        ("[mounts]\n1:\\=/\n", 2, "not a drive"),
        ("[mounts]\nC:\\..=/\n", 2, "not a drive"),
        ("[mounts]\nC:\\=/\nc:=/\n", 3, "twice"),
        ("[mounts]\nnonsense\n", 2, "key=value"),
        ("C:\\=/\n", 1, "section"),
        ("[colours]\n", 1, "unknown section"),
        // Ignoring an exclusion would show what the user wants hidden.
        ("[exclude]\nnative=~/.ssh\n", 1, "not supported yet"),
    ] {
        write_config(&file, text, 0o600);
        let error = MountTable::default().apply_user_file(&file, &Home(None)).unwrap_err();
        let place = format!("{}:{line}: ", file.display());
        assert!(error.starts_with(&place) && error.contains(problem), "{text:?}: {error}");
    }
}

#[test]
fn a_file_that_others_can_write_is_refused() {
    let file = scratch("unsafe").join("config.ini");
    write_config(&file, "[mounts]\n", 0o666);
    let error = MountTable::default().apply_user_file(&file, &Home(None)).unwrap_err();
    assert!(error.contains("writable"), "{error}");
    // A system file of an ordinary user is not the administrator's.
    write_config(&file, "[mounts]\n", 0o600);
    if unsafe { libc::geteuid() } != 0 {
        let error = MountTable::default().apply_system_file(&file, &Home(None)).unwrap_err();
        assert!(error.contains("administrator"), "{error}");
    }
}

#[test]
fn a_fifo_configuration_is_rejected_without_blocking() {
    const FILE_ENV: &str = "BAT_TEST_CONFIG_FIFO";
    if let Some(file) = std::env::var_os(FILE_ENV) {
        let file = PathBuf::from(file);
        for system in [false, true] {
            let mut table = MountTable::default();
            let result = if system {
                table.apply_system_file(&file, &Home(None))
            } else {
                table.apply_user_file(&file, &Home(None))
            };
            let error = result.unwrap_err();
            assert!(error.contains("regular file"), "{error}");
            assert!(error.contains(&file.display().to_string()), "{error}");
        }
        return;
    }

    let file = scratch("fifo").join("config.ini");
    let path = std::ffi::CString::new(file.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "a_fifo_configuration_is_rejected_without_blocking", "--nocapture"])
        .env(FILE_ENV, &file)
        .stdin(Stdio::null());
    let mut process = Running(command.spawn().expect("start FIFO test"));
    assert_eq!(process.exit_code(), Some(0));
}

#[cfg(target_os = "linux")]
#[test]
fn a_device_is_rejected_before_it_is_opened() {
    const CHILD: &str = "BAT_TEST_CONFIG_DEVICE";
    if std::env::var_os(CHILD).is_some() {
        let error = MountTable::default()
            .apply_user_file(Path::new("/dev/tty"), &Home(None))
            .unwrap_err();
        assert!(error.contains("regular file"), "{error}");
        return;
    }

    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "a_device_is_rejected_before_it_is_opened", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::null());
    // SAFETY: setsid is async-signal-safe and does not access shared state.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut process = Running(command.spawn().expect("start device test"));
    assert_eq!(process.exit_code(), Some(0));
}

/// `~` in `-m` is expanded, as the earlier C# implementation does; the shell
/// leaves it alone in `c=~/work`.
#[test]
fn options_take_native_absolute_paths_and_the_home_directory() {
    let root = scratch("options");
    let home = Home(Some(root.join("home")));
    let mut table = MountTable::default();
    table.apply_options(&["c=~/work", "D:\\Sub\\Dir=/"], &home).unwrap();
    assert_eq!(listed(&table, &root), ["A:\\=/", "C:\\=home/work", "D:\\Sub\\Dir=/"]);

    for bad in ["c", "c=work", "c=/no/such/directory", "cc=/", "=/"] {
        let error = MountTable::default().apply_options(&[bad], &home).unwrap_err();
        assert!(error.starts_with(&format!("-m {bad}: ")), "{bad}: {error}");
    }
    assert!(MountTable::default().apply_options(&["c=/", "C:\\=/"], &home).is_err());
}
