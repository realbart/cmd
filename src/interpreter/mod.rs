//! Runs what the user asked for. Without arguments `bat` reads and runs command
//! lines itself; the `-c` and `-k` forms run command text in that interpreter.

mod attrib;
mod batch;
mod builtins;
mod call;
mod cd;
mod command_text;
pub(crate) mod copy;
mod del;
mod dir;
pub(crate) mod doskey;
mod echo;
mod endlocal;
mod environment;
mod execute;
mod r#exit;
mod external;
mod r#for;
mod goto;
pub(crate) mod help;
mod r#if;
pub(crate) mod input;
mod labels;
mod line_editor;
mod md;
mod mklink;
mod move_;
mod paths;
mod pipeline;
mod program;
mod programs;
mod prompt;
mod rd;
mod reader;
mod redirection;
mod rem;
mod ren;
mod repl;
mod scope;
pub(crate) mod session;
mod set;
mod setlocal;
mod settings;
mod shift;
mod type_;

pub use settings::Settings;

use crate::mappings::MountTable;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

const PATH_VARIABLE: &str = "PATH";
const COMMAND_EXTENSION_VERSION: i32 = 2;
const SHELL: &str = "sh";
const SHELL_EXECUTABLE: &str = "/bin/sh";
/// Runs command text and exits.
pub const RUN_OPTION: &str = "-c";
/// Runs command text and continues in the same session.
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
    /// What the session starts with.
    pub settings: Settings,
}

/// Whether the arguments start a session rather than run one program.
fn starts_session(arguments: &[OsString]) -> bool {
    arguments
        .first()
        .is_none_or(|option| option == RUN_OPTION || option == KEEP_OPTION)
}

/// Performs the request and returns its exit status.
pub fn run(context: &Context) -> io::Result<i32> {
    match context.arguments.first() {
        Some(option) if option == RUN_OPTION => {
            let command = command_text::compose(&context.arguments[1..])?;
            repl::run(context, Some(command), false)
        }
        Some(option) if option == KEEP_OPTION => {
            let command = command_text::compose(&context.arguments[1..])?;
            repl::run(context, Some(command), true)
        }
        Some(_) => program::run(context),
        None => repl::run(context, None, true),
    }
}
