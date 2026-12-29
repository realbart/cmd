//! Runs what the user asked for. Without arguments `bat` reads and runs command
//! lines itself; the command forms are still interpreted by `sh`.

mod builtins;
mod execute;
mod external;
mod prompt;
mod reader;
mod repl;
mod session;
mod shell;

use std::env;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

const PATH_VARIABLE: &str = "PATH";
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
}

/// Performs the request and returns its exit status.
pub fn run(context: &Context) -> io::Result<i32> {
    if context.arguments.is_empty() {
        repl::run(context)
    } else {
        shell::run(context)
    }
}

/// The `PATH` of the session: the DOS directory in front of the inherited one.
fn search_path(context: &Context) -> io::Result<OsString> {
    let inherited = env::var_os(PATH_VARIABLE).unwrap_or_default();
    let directories =
        std::iter::once(context.dos_directory.clone()).chain(env::split_paths(&inherited));
    env::join_paths(directories)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
}
