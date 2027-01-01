//! Builds the DOS command files into `dos/` next to `bat`. Cargo cannot name its
//! own outputs `cmd.exe`, so the compiler is called directly.

mod build_version;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CMD_SOURCE: &str = "commands/cmd.rs";
const HELP_SOURCE: &str = "commands/help.rs";
const TREE_SOURCE: &str = "commands/tree.rs";
const DOSKEY_SOURCE: &str = "commands/doskey.rs";
const XCOPY_SOURCE: &str = "commands/xcopy.rs";
const SHARED_SOURCE: &str = "src/module_interface.rs";
const CMD_COMMAND_FILE: &str = "cmd.exe";
const HELP_COMMAND_FILE: &str = "help.exe";
const TREE_COMMAND_FILE: &str = "tree.exe";
const DOSKEY_COMMAND_FILE: &str = "doskey.exe";
const XCOPY_COMMAND_FILE: &str = "xcopy.exe";
/// The directory of a profile under which cargo puts every `OUT_DIR`. How deep
/// below it differs between cargo versions.
const BUILD_DIRECTORY: &str = "build";

fn main() {
    for path in [
        CMD_SOURCE,
        HELP_SOURCE,
        TREE_SOURCE,
        DOSKEY_SOURCE,
        XCOPY_SOURCE,
        SHARED_SOURCE,
        "build.rs",
        "build_version.rs",
        "Cargo.toml",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let manifest = fs::read_to_string("Cargo.toml").expect("read Cargo.toml");
    let number = build_version::current(&manifest).expect("calculate build version");
    println!(
        "cargo:rustc-env=BAT_VERSION={}.{}",
        env!("CARGO_PKG_VERSION"),
        number
    );
    let dos_directory = profile_directory().join("dos");
    fs::create_dir_all(&dos_directory).expect("create the DOS directory");
    build_module(CMD_SOURCE, "cmd", &dos_directory.join(CMD_COMMAND_FILE));
    let help = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("help");
    compile_module(HELP_SOURCE, "help", &help);
    let output = dos_directory.join(HELP_COMMAND_FILE);
    println!("cargo:rerun-if-changed={}", output.display());
    install_module(&help, &output);
    make_data_file(&output);
    build_module(TREE_SOURCE, "tree", &dos_directory.join(TREE_COMMAND_FILE));
    build_module(
        DOSKEY_SOURCE,
        "doskey",
        &dos_directory.join(DOSKEY_COMMAND_FILE),
    );
    build_module(
        XCOPY_SOURCE,
        "xcopy",
        &dos_directory.join(XCOPY_COMMAND_FILE),
    );
    let obsolete = dos_directory.join("help.com");
    match fs::remove_file(&obsolete) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("remove obsolete help.com: {error}"),
    }
}

fn build_module(source: &str, crate_name: &str, output: &Path) {
    println!("cargo:rerun-if-changed={}", output.display());
    let built = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"))
        .join(output.file_name().expect("command file has a name"));
    compile_module(source, crate_name, &built);
    install_module(&built, output);
    make_data_file(output);
}

fn install_module(built: &Path, output: &Path) {
    let contents = fs::read(built).expect("read built command file");
    match fs::read(output) {
        Ok(existing) if existing == contents => return,
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("read installed command file: {error}"),
    }
    if let Err(error) = fs::copy(built, output) {
        panic!("install command file: {error}");
    }
}

fn profile_directory() -> PathBuf {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let build = out.ancestors().find(|path| path.ends_with(BUILD_DIRECTORY));
    build
        .and_then(|path| path.parent())
        .expect("profile directory")
        .to_owned()
}

fn compile_module(source: &str, crate_name: &str, output: &Path) {
    let compiler = env::var_os("RUSTC").expect("cargo sets RUSTC");
    let status = Command::new(compiler)
        .args([
            "--edition",
            "2021",
            "--crate-type",
            "cdylib",
            "--crate-name",
            crate_name,
        ])
        .args(["--target", &env::var("TARGET").expect("cargo sets TARGET")])
        .args([
            "-C",
            "opt-level=s",
            "-C",
            "panic=abort",
            "-C",
            "strip=symbols",
        ])
        .arg("-o")
        .arg(output)
        .arg(source)
        .status()
        .expect("run the compiler");
    assert!(status.success(), "cannot build {crate_name} module");
}

/// Command files are loaded by `bat`, never executed, and only their owner changes them.
fn make_data_file(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o644))
            .expect("set the permissions of the command file");
    }
}
