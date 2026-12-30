//! Runs what the user asked for. Without arguments `bat` reads and runs command
//! lines itself; the `-c` and `-k` forms are still interpreted by `sh`.

mod builtins;
mod environment;
mod execute;
mod external;
mod paths;
mod pipeline;
mod programs;
mod prompt;
mod reader;
mod redirection;
mod repl;
mod session;
mod shell;

use crate::mappings::MountTable;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

const PATH_VARIABLE: &str = "PATH";
const SHELL: &str = "sh";
const SHELL_EXECUTABLE: &str = "/bin/sh";
/// Runs one command and exits.
pub const RUN_OPTION: &str = "-c";
/// Runs one command and stays in the shell.
pub const KEEP_OPTION: &str = "-k";

/// What the interpreter is asked to do; directory and environment are inherited.
pub struct Context {
    /// A command form or a program with its arguments; empty for a session.
    pub arguments: Vec<OsString>,
    /// Whether the user sits at a terminal and should get a prompt.
    pub interactive: bool,
    /// Searched before the rest of `PATH`.
    pub dos_directory: PathBuf,
    /// The drives of a session at the prompt.
    pub mounts: MountTable,
}

/// Performs the request and returns its exit status.
pub fn run(context: &Context) -> io::Result<i32> {
    if context.arguments.is_empty() {
        repl::run(context)
    } else {
        shell::run(context)
    }
}
