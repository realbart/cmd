//! How `bat` finds the DOS directory: the one holding a recognizable `cmd.exe`.

mod common;

use common::{run_piped, Output};
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The permissions of installed command files.
const INSTALLED: u32 = 0o644;

/// A directory with its own `bat` and nothing else.
struct Product(PathBuf);

impl Product {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("product-{name}"));
        // Absent on the first run.
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create product directory");
        // A link, because executing a freshly written copy can fail while another test forks.
        fs::hard_link(env!("CARGO_BIN_EXE_bat"), root.join("bat")).expect("link bat");
        Self(root)
    }

    fn file(&self, path: &str, contents: &[u8], mode: u32) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).expect("create directory");
        fs::write(&path, contents).expect("write file");
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("set permissions");
    }

    /// The first directory of the session `PATH`.
    fn dos_directory(&self) -> PathBuf {
        dos_directory_seen_by(&self.0.join("bat"))
    }
}

fn built_cmd() -> Vec<u8> {
    let path = Path::new(env!("CARGO_BIN_EXE_bat"))
        .with_file_name("dos")
        .join("cmd.exe");
    fs::read(path).expect("the build provides dos/cmd.exe")
}

fn run(bat: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(bat);
    command.args(args);
    run_piped(command, Vec::new())
}

fn dos_directory_seen_by(bat: &Path) -> PathBuf {
    let mut command = Command::new(bat);
    command.env_remove("PATH");
    let output = run_piped(command, b"echo %PATH%\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    let shown = String::from_utf8(output.stdout).expect("path");
    let path = shown.trim_end().strip_prefix("A:").expect("root drive");
    PathBuf::from(path.replace('\\', "/"))
}

#[test]
fn without_cmd_nothing_is_interpreted() {
    let product = Product::new("absent");
    let bat = product.0.join("bat");

    let output = run(&bat, &["-c", "echo interpreted"]);
    assert_ne!(output.status, 0);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("cmd.exe"), "{}", output.stderr);
    assert!(
        output.stderr.contains(product.0.to_str().unwrap()),
        "{}",
        output.stderr
    );

    assert_eq!(run(&bat, &["--help"]).status, 0);
}

#[test]
fn only_an_intact_and_protected_cmd_counts() {
    let product = Product::new("impostors");
    let cmd = built_cmd();
    let renamed = fs::read(env!("CARGO_BIN_EXE_bat")).expect("read another program");
    product.file("cmd.exe", &renamed, INSTALLED);
    product.file("a/cmd.exe", &cmd[..cmd.len() / 2], INSTALLED);
    product.file("b/cmd.exe", &cmd, 0o666);
    product.file("c/cmd.exe", b"MZ not a module", INSTALLED);
    product.file("deeper/dos/cmd.exe", &cmd, INSTALLED);

    assert_eq!(product.dos_directory(), product.0.join("deeper/dos"));
}

#[test]
fn marker_outside_its_elf_section_does_not_identify_cmd() {
    let product = Product::new("marker-outside-section");
    let mut cmd = built_cmd();
    let marker = b"BAT cmd module\0\x04";
    let marker_offset = cmd
        .windows(marker.len())
        .position(|bytes| bytes == marker)
        .unwrap();
    let read_u16 = |at: usize| u16::from_le_bytes(cmd[at..at + 2].try_into().unwrap()) as usize;
    let read_u64 = |at: usize| u64::from_le_bytes(cmd[at..at + 8].try_into().unwrap()) as usize;
    let table = read_u64(0x28);
    let entry_size = read_u16(0x3a);
    let count = read_u16(0x3c);
    let section = (0..count)
        .map(|index| table + index * entry_size)
        .find(|&header| {
            let offset = read_u64(header + 24);
            let size = read_u64(header + 32);
            offset <= marker_offset && marker_offset + marker.len() <= offset + size
        })
        .expect("marker section");
    let section_offset = read_u64(section + 24);
    let truncated_size = (marker_offset + marker.len() - 1 - section_offset) as u64;
    cmd[section + 32..section + 40].copy_from_slice(&truncated_size.to_le_bytes());

    product.file("a/cmd.exe", &cmd, INSTALLED);
    product.file("b/cmd.exe", &built_cmd(), INSTALLED);
    assert_eq!(product.dos_directory(), product.0.join("b"));
}

#[test]
fn the_shallowest_and_then_first_candidate_wins() {
    let product = Product::new("order");
    for path in ["a/nested/cmd.exe", "c/cmd.exe", "b/CMD.EXE"] {
        product.file(path, &built_cmd(), INSTALLED);
    }

    assert_eq!(product.dos_directory(), product.0.join("b"));
}

#[test]
fn links_lead_to_bat_but_linked_directories_are_not_searched() {
    let product = Product::new("links");
    let elsewhere = Product::new("links-elsewhere");
    elsewhere.file("cmd.exe", &built_cmd(), INSTALLED);
    symlink(&elsewhere.0, product.0.join("a")).expect("link directory");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    let link = elsewhere.0.join("link-to-bat");
    symlink(product.0.join("bat"), &link).expect("link bat");

    assert_eq!(dos_directory_seen_by(&link), product.0.join("dos"));
}

#[test]
fn a_dos_directory_with_a_native_path_separator_can_start_a_session() {
    let product = Product::new("colon:dos");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    let dos = product.0.join("dos");
    let mount = format!("w={}", dos.display());

    let mut command = Command::new(product.0.join("bat"));
    command
        .args(["-m", &mount])
        .env("PATH", "/usr/bin")
        .env_remove("PROMPT");
    let input = b"echo %PATH%\nA:\\usr\\bin\\printenv PATH\n";
    let output = run_piped(command, input.to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"W:\\;A:\\usr\\bin\n/usr/bin\n");
    assert!(output.stderr.contains("native PATH"), "{}", output.stderr);

    for (inherited, expected) in [(None, "W:\\\n"), (Some(""), "W:\\;.\n")] {
        let mut command = Command::new(product.0.join("bat"));
        command
            .args(["-m", &mount])
            .env_remove("PATH")
            .env_remove("PROMPT");
        if let Some(inherited) = inherited {
            command.env("PATH", inherited);
        }

        let output = run_piped(command, b"echo %PATH%\n".to_vec());
        assert_eq!(output.status, 0, "{}", output.stderr);
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.contains("native PATH"), "{}", output.stderr);
    }

    let mut command = Command::new(product.0.join("bat"));
    command.env("PATH", "/usr/bin").env_remove("PROMPT");
    let output = run_piped(command, input.to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"A:\\usr\\bin\n/usr/bin\n");
    assert!(
        output
            .stderr
            .contains("1 PATH entries cannot be represented"),
        "{}",
        output.stderr
    );

    let alias = Product::new("colon-alias").0.join("dos-link");
    symlink(&dos, &alias).unwrap();
    let inherited = format!("/usr/bin:{}", alias.display());
    let shown_alias = format!("A:{}", alias.display().to_string().replace('/', "\\"));
    let mut command = Command::new(product.0.join("bat"));
    command
        .args(["-m", &mount])
        .env("PATH", &inherited)
        .env_remove("PROMPT");
    let output = run_piped(command, input.to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("A:\\usr\\bin;{shown_alias}\n{inherited}\n")
    );
    assert_eq!(output.stderr, "");

    let hidden = alias.parent().unwrap().join("dos;alias");
    symlink(&dos, &hidden).unwrap();
    let inherited = format!("/usr/bin:{}", hidden.display());
    let mut command = Command::new(product.0.join("bat"));
    command.env("PATH", &inherited).env_remove("PROMPT");
    let output = run_piped(command, input.to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("A:\\usr\\bin\n{inherited}\n")
    );
    assert!(
        output
            .stderr
            .contains("1 PATH entries cannot be represented"),
        "{}",
        output.stderr
    );
}

#[test]
fn unrepresentable_native_dos_path_is_warned_and_not_split() {
    let product = Product::new("native:separator-warning");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    let dos = product.0.join("dos");
    let mount = format!("w={}", dos.display());
    let mut command = Command::new(product.0.join("bat"));
    command
        .args(["-m", &mount])
        .env("PATH", "/usr/bin")
        .env_remove("PROMPT");
    let output = run_piped(command, b"A:\\usr\\bin\\printenv PATH\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"/usr/bin\n");
    assert!(output.stderr.contains("native PATH"), "{}", output.stderr);
    assert!(
        !output.stderr.contains(dos.to_str().unwrap()),
        "{}",
        output.stderr
    );

    for option in ["-c", "-k"] {
        let mut command = Command::new(product.0.join("bat"));
        command
            .args(["-m", &mount, option, "/usr/bin/printenv PATH"])
            .env("PATH", "/usr/bin");
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(output.stdout, b"/usr/bin\n", "{option}");
        assert!(
            output.stderr.contains("native PATH"),
            "{option}: {}",
            output.stderr
        );
        assert!(
            !output.stderr.contains(dos.to_str().unwrap()),
            "{option}: {}",
            output.stderr
        );
    }

    let mut command = Command::new(product.0.join("bat"));
    command
        .args(["-m", &mount, "/usr/bin/printenv", "PATH"])
        .env("PATH", "/usr/bin");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"/usr/bin\n");
    assert!(output.stderr.contains("native PATH"), "{}", output.stderr);
    assert!(
        !output.stderr.contains(dos.to_str().unwrap()),
        "{}",
        output.stderr
    );
}

#[test]
fn native_child_searches_dos_directory_only_while_it_is_in_session_path() {
    let product = Product::new("native-child-lookup");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    symlink("/usr/bin/true", product.0.join("dos/dos-probe")).unwrap();
    let probe = "A:\\usr\\bin\\sh -c \"dos-probe && echo found\"\n";

    let mut command = Command::new(product.0.join("bat"));
    command.env("PATH", "/usr/bin").env_remove("PROMPT");
    let output = run_piped(command, probe.as_bytes().to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"found\n");

    let mut command = Command::new(product.0.join("bat"));
    command.env("PATH", "/usr/bin").env_remove("PROMPT");
    let input = format!("set PATH=A:\\usr\\bin\n{probe}");
    let output = run_piped(command, input.into_bytes());
    assert_eq!(output.status, 127, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
}

#[test]
fn direct_program_and_text_fallback_use_startup_dos_path() {
    let product = Product::new("direct-native-path");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    symlink("/usr/bin/printenv", product.0.join("dos/dos-native")).unwrap();
    product.file(
        "dos/dos-script",
        b"printf '%s\\n' \"$PATH\" \"$USERPROFILE\"\n",
        0o755,
    );

    let mut native = Command::new(product.0.join("bat"));
    native
        .args(["dos-native", "BAT_PROBE"])
        .env("PATH", "/usr/bin")
        .env("BAT_PROBE", "found");
    let output = run_piped(native, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"found\n");

    let mut script = Command::new(product.0.join("bat"));
    script
        .args(["dos-script"])
        .env("PATH", "/usr/bin")
        .env("HOME", "/tmp");
    script.env("USERPROFILE", "inherited");
    let output = run_piped(script, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        output.stdout,
        format!("{}:/usr/bin\n/tmp\n", product.0.join("dos").display()).as_bytes()
    );

    let alias = product.0.join("dos-alias");
    symlink(product.0.join("dos"), &alias).unwrap();
    let inherited = format!("/usr/bin:{}", alias.display());
    let mut command = Command::new(product.0.join("bat"));
    command
        .args(["/usr/bin/printenv", "PATH"])
        .env("PATH", &inherited);
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{inherited}\n").as_bytes());
}

#[test]
fn command_forms_find_native_programs_in_dos_directory() {
    let product = Product::new("shell-native-path");
    product.file("dos/cmd.exe", &built_cmd(), INSTALLED);
    symlink("/usr/bin/printenv", product.0.join("dos/dos-native")).unwrap();
    symlink("/usr/bin/false", product.0.join("dos/sh")).unwrap();

    for (option, input, expected) in [
        ("-c", &b""[..], &b"found\n"[..]),
        (
            "-k",
            &b"dos-native BAT_PROBE\nexit\n"[..],
            &b"found\nfound\n"[..],
        ),
    ] {
        let mut command = Command::new(product.0.join("bat"));
        command
            .args([option, "dos-native BAT_PROBE"])
            .env("PATH", "/usr/bin")
            .env("BAT_PROBE", "found");
        let output = run_piped(command, input.to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(output.stdout, expected, "{option}: {}", output.stderr);
    }

    let alias = product.0.join("dos-alias");
    symlink(product.0.join("dos"), &alias).unwrap();
    let inherited = format!("/usr/bin:{}", alias.display());
    for option in ["-c", "-k"] {
        let mut command = Command::new(product.0.join("bat"));
        command
            .args([option, "/usr/bin/printenv PATH"])
            .env("PATH", &inherited);
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(
            output.stdout,
            format!("{inherited}\n").as_bytes(),
            "{option}"
        );
    }
}
