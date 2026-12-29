//! Runs what the user asked for. Until the batch parser exists, `sh` interprets it.

use crate::platform;
use std::env;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::Command;

const PATH_VARIABLE: &str = "PATH";
const SHELL: &str = "sh";
const INTERACTIVE_SHELL: &str = "sh -i";
/// Runs one command and exits.
pub const RUN_OPTION: &str = "-c";
/// Runs one command and stays in the shell.
pub const KEEP_OPTION: &str = "-k";

/// What the interpreter is asked to do; directory and environment are inherited.
pub struct Context {
    /// A command form or a program with its arguments; empty for a shell.
    pub arguments: Vec<OsString>,
    /// Whether the user sits at a terminal and should get a prompt.
    pub interactive: bool,
    /// Searched before the rest of `PATH`.
    pub dos_directory: PathBuf,
}

/// Performs the request and returns its exit status.
pub fn run(context: &Context) -> io::Result<i32> {
    let mut command = shell_command(context);
    command.env(PATH_VARIABLE, search_path(context)?);
    platform::run_in_foreground(&mut command)
}

/// The `PATH` of the session: the DOS directory in front of the inherited one.
fn search_path(context: &Context) -> io::Result<OsString> {
    let inherited = env::var_os(PATH_VARIABLE).unwrap_or_default();
    let directories =
        std::iter::once(context.dos_directory.clone()).chain(env::split_paths(&inherited));
    env::join_paths(directories)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
}

fn shell_command(context: &Context) -> Command {
    let mut command = Command::new(SHELL);
    let Some((first, rest)) = context.arguments.split_first() else {
        if context.interactive {
            command.arg("-i");
        }
        return command;
    };
    if first == RUN_OPTION || first == KEEP_OPTION {
        let (script, parameters) = match rest.split_first() {
            Some((script, parameters)) => (script.clone(), parameters),
            None => (OsString::new(), rest),
        };
        let script = if first == KEEP_OPTION {
            stay_after(script, context.interactive)
        } else {
            script
        };
        // The word after the script becomes `$0`, the parameters follow it.
        command.arg(RUN_OPTION).arg(script).arg(SHELL).args(parameters);
    } else {
        // Passing the words as parameters keeps words such as `--help` from being
        // read as options of the shell.
        command.arg(RUN_OPTION).arg("exec \"$@\"").arg(SHELL).args(&context.arguments);
    }
    command
}

/// Extends a script so that a new shell takes over after it, which keeps the
/// directory and the exported variables.
fn stay_after(mut script: OsString, interactive: bool) -> OsString {
    script.push("\nexec ");
    script.push(if interactive { INTERACTIVE_SHELL } else { SHELL });
    script
}
