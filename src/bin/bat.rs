//! The launcher: handles the options of `bat` and hands the rest to the interpreter.

use bat::dos_directory;
use bat::interpreter::{self, Context, Settings};
use bat::mappings::{MountTable, MOUNT_OPTION};
use bat::platform;
use std::ffi::OsString;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const CANNOT_START: u8 = 127;

const HELP: &str = "\
Usage: bat [-m <DRIVE>=<DIRECTORY>]... [-q] [--delayed-expansion[=on|off]] [-c <COMMAND> | -k <COMMAND> | PROGRAM [ARGS]...]

Without a command, bat shows a prompt, or reads command lines from standard
input when that is redirected. These lines are cmd.exe syntax: ECHO, SET, CD,
EXIT, the operators &, && and ||, command blocks, programs, redirections and
pipes.

Command forms:
  -c <COMMAND> [ARGS]...   Run command text in Bat's interpreter, then exit
  -k <COMMAND> [ARGS]...   Run command text, then continue reading commands
  PROGRAM [ARGS]...        Run one program with exactly these arguments

The command language of -c and -k is Bat's, not `sh` syntax. COMMAND is literal
command text; extra ARGS are appended, quoted when empty or containing
whitespace or command metacharacters. A double quote in an extra ARGS value is
rejected; line breaks in extra ARGS values are rejected as well.
Use an explicit `sh -c` command when shell syntax is needed. A directly
specified native program receives the startup session environment.
Executable text without an interpreter uses /bin/sh as a fallback.

bat needs its cmd.exe in the directory of its own program file or below it, and
adds the directory that holds it to PATH if it is not already there.

Options:
  -m <DRIVE>=<DIRECTORY>   Show a directory as a drive, or as a directory on
                           one: -m c=/srv/data, -m 'w:\\work=~/work'. An empty
                           directory shows nothing there. Repeatable; comes
                           before the other arguments.
  -q, --quiet              Start the session with echo off, as cmd /q does. For
                           the prompt, -c and -k; not with PROGRAM. Comes
                           before the command.
  --delayed-expansion[=on|off]
                           Expand !name!, !name:old=new! and !name:~start,length!
                           when each command runs, as cmd /v:on does; off by
                           default. Same rules as -q.
  -h, --help               Show this help
  -v, --version            Show version information

Without settings, / is drive A:. [mounts] in /etc/bat/config.ini and then in
~/.bat/config.ini change that, and -m overrides both for this session. The
drives are those of the prompt: C: or X:, CD [/D], %CD% and redirections use
them, without regard to case. PATH is shown in Windows form, such as
A:\\usr\\bin;A:\\bin, and programs are looked for in the current directory and
then there. They get a native PATH; their arguments stay as typed.

The exit status is that of the command, or 128 plus the signal number when a
signal ended the command.
";

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).peekable();
    let mut mounts = Vec::new();
    let mut settings = Settings::default();
    loop {
        if arguments.next_if(|argument| argument == MOUNT_OPTION).is_some() {
            match arguments.next() {
                Some(value) => mounts.push(value),
                None => return cannot_start("-m needs a value, such as c=/srv/data"),
            }
            continue;
        }
        let Some(argument) = arguments.peek() else { break };
        match settings.accept(argument) {
            Ok(true) => {
                arguments.next();
            }
            Ok(false) => break,
            Err(error) => return cannot_start(&error),
        }
    }
    match arguments.peek().and_then(|first| first.to_str()) {
        Some("-h" | "--help") => print(HELP),
        Some("-v" | "--version") => print(concat!("bat ", env!("BAT_VERSION"), "\n")),
        _ => interpret(&mounts, settings, arguments.collect()),
    }
}

fn print(text: &str) -> ExitCode {
    match io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => output_error(error),
    }
}

fn output_error(error: io::Error) -> ExitCode {
    match error.kind() {
        // A reader that closes the pipe early has seen enough.
        io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        _ => cannot_start(&format!("cannot write output: {error}")),
    }
}

fn interpret(mount_options: &[OsString], settings: Settings, arguments: Vec<OsString>) -> ExitCode {
    if let Err(error) = settings.check_command(&arguments) {
        return cannot_start(&error);
    }
    let mounts = match MountTable::load(mount_options) {
        Ok(table) => table,
        Err(error) => return cannot_start(&error),
    };
    let dos_directory = match find_dos_directory() {
        Ok(directory) => directory,
        Err(error) => return cannot_start(&error),
    };
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    if interactive && (arguments.is_empty() || arguments.first().is_some_and(|arg| arg == "-k")) {
        let banner = if platform::locale_excludes_emoji() {
            concat!("(|\\^-.-^/|) Bat ", env!("BAT_VERSION"), "\n")
        } else {
            concat!("🦇 Bat ", env!("BAT_VERSION"), "\n")
        };
        if let Err(error) = io::stdout().write_all(banner.as_bytes()) {
            return output_error(error);
        }
    }
    let context = Context { arguments, interactive, dos_directory, mounts, settings };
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
