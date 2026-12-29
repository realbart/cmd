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

    /// The first directory of the `PATH` that a command gets.
    fn dos_directory(&self) -> PathBuf {
        dos_directory_seen_by(&self.0.join("bat"))
    }
}

fn built_cmd() -> Vec<u8> {
    let path = Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos").join("cmd.exe");
    fs::read(path).expect("the build provides dos/cmd.exe")
}

fn run(bat: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(bat);
    command.args(args);
    run_piped(command, Vec::new())
}

fn dos_directory_seen_by(bat: &Path) -> PathBuf {
    let output = run(bat, &["-c", "printf %s \"${PATH%%:*}\""]);
    assert_eq!(output.status, 0, "{}", output.stderr);
    PathBuf::from(String::from_utf8(output.stdout).expect("path"))
}

#[test]
fn without_cmd_nothing_is_interpreted() {
    let product = Product::new("absent");
    let bat = product.0.join("bat");

    let output = run(&bat, &["-c", "echo interpreted"]);
    assert_ne!(output.status, 0);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("cmd.exe"), "{}", output.stderr);
    assert!(output.stderr.contains(product.0.to_str().unwrap()), "{}", output.stderr);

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
