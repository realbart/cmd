//! Builds the DOS command files into `dos/` next to `bat`. Cargo cannot name its
//! own outputs `cmd.exe`, so the compiler is called directly.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCE: &str = "commands/cmd.rs";
const SHARED_SOURCE: &str = "src/module_interface.rs";
const COMMAND_FILE: &str = "cmd.exe";
/// The directory of a profile under which cargo puts every `OUT_DIR`. How deep
/// below it differs between cargo versions.
const BUILD_DIRECTORY: &str = "build";

fn main() {
    for path in [SOURCE, SHARED_SOURCE, "build.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let dos_directory = profile_directory().join("dos");
    fs::create_dir_all(&dos_directory).expect("create the DOS directory");
    let output = dos_directory.join(COMMAND_FILE);
    compile_module(&output);
    make_data_file(&output);
}

fn profile_directory() -> PathBuf {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let build = out.ancestors().find(|path| path.ends_with(BUILD_DIRECTORY));
    build.and_then(|path| path.parent()).expect("profile directory").to_owned()
}

fn compile_module(output: &Path) {
    let compiler = env::var_os("RUSTC").expect("cargo sets RUSTC");
    let status = Command::new(compiler)
        .args(["--edition", "2021", "--crate-type", "cdylib", "--crate-name", "cmd"])
        .args(["--target", &env::var("TARGET").expect("cargo sets TARGET")])
        .args(["-C", "opt-level=s", "-C", "panic=abort", "-C", "strip=symbols"])
        .arg("-o")
        .arg(output)
        .arg(SOURCE)
        .status()
        .expect("run the compiler");
    assert!(status.success(), "cannot build {COMMAND_FILE}");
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
