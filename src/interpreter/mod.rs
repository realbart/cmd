//! Runs what the user asked for. Without arguments `bat` reads and runs command
//! lines itself; the command forms are still interpreted by `sh`.

mod builtins;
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

/// The native `PATH` of the session: the inherited one, with the DOS directory in
/// front unless it is there already.
fn native_search_path(context: &Context) -> io::Result<OsString> {
    let mut directories: Vec<PathBuf> = env::var_os(PATH_VARIABLE)
        .map(|inherited| env::split_paths(&inherited).collect())
        .unwrap_or_default();
    let dos_directory = context.dos_directory.canonicalize()?;
    let present = directories.iter().any(|directory| {
        // Relative entries change meaning after CD; keep a stable DOS entry.
        // A missing or inaccessible entry cannot be used as this alias.
        directory.is_absolute()
            && directory.canonicalize().is_ok_and(|resolved| resolved == dos_directory)
    });
    if !present {
        directories.insert(0, context.dos_directory.clone());
    }
    env::join_paths(directories)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
}
