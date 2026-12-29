//! The launcher: handles the options of `bat` and hands the rest to the interpreter.

use bat::dos_directory;
use bat::interpreter::{self, Context};
use std::ffi::OsString;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const CANNOT_START: u8 = 127;

const HELP: &str = "\
Usage: bat [-c <COMMAND> | -k <COMMAND> | PROGRAM [ARGS]...]

Without a command, bat starts an interactive shell, or reads commands from
standard input when that is redirected.

Command forms:
  -c <COMMAND> [ARGS]...   Run a command string and exit; ARGS become $1, $2, ...
  -k <COMMAND> [ARGS]...   Run a command string, then stay in the shell
  PROGRAM [ARGS]...        Run one program with exactly these arguments

The command language is currently that of `sh`; the batch interpreter is not
implemented yet.

bat needs its cmd.exe in the directory of its own program file or below it, and
puts the directory that holds it in front of PATH.

Options:
  -h, --help      Show this help
  -v, --version   Show version information

The exit status is that of the command, or 128 plus the signal number when a
signal ended the command.
";

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    match arguments.first().and_then(|first| first.to_str()) {
        Some("-h" | "--help") => print(HELP),
        Some("-v" | "--version") => print(concat!("bat ", env!("CARGO_PKG_VERSION"), "\n")),
        _ => interpret(arguments),
    }
}

fn print(text: &str) -> ExitCode {
    // A reader that closes the pipe early has seen enough; that is not an error.
    let _ = std::io::stdout().write_all(text.as_bytes());
    ExitCode::SUCCESS
}

fn interpret(arguments: Vec<OsString>) -> ExitCode {
    let dos_directory = match find_dos_directory() {
        Ok(directory) => directory,
        Err(error) => return cannot_start(&error),
    };
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let context = Context { arguments, interactive, dos_directory };
    match interpreter::run(&context) {
        // Exit statuses of processes fit in a byte on Unix.
        Ok(status) => ExitCode::from(status as u8),
        Err(error) => cannot_start(&format!("cannot run the command: {error}")),
    }
}

/// Looks next to the program file of `bat`, after resolving links to it.
fn find_dos_directory() -> Result<PathBuf, String> {
    let program = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|error: io::Error| format!("cannot locate the program file: {error}"))?;
    let root = program.parent().ok_or("the program file has no directory")?;
    dos_directory::find(root).ok_or_else(|| {
        format!("no valid cmd.exe in {} or below it", root.display())
    })
}

fn cannot_start(reason: &str) -> ExitCode {
    eprintln!("bat: {reason}");
    ExitCode::from(CANNOT_START)
}
