//! The forms that `sh` still interprets: `-c`, `-k` and running one program.

use super::{native_search_path, Context, KEEP_OPTION, PATH_VARIABLE, RUN_OPTION};
use crate::platform;
use std::ffi::OsString;
use std::io;
use std::process::Command;

const SHELL: &str = "sh";
const INTERACTIVE_SHELL: &str = "sh -i";

pub fn run(context: &Context) -> io::Result<i32> {
    let mut command = shell_command(context);
    command.env(PATH_VARIABLE, native_search_path(context)?);
    platform::run_in_foreground(&mut command)
}

fn shell_command(context: &Context) -> Command {
    let mut command = Command::new(SHELL);
    match context.arguments.split_first() {
        Some((first, rest)) if first == RUN_OPTION || first == KEEP_OPTION => {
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
        }
        _ => {
            // Passing the words as parameters keeps words such as `--help` from
            // being read as options of the shell.
            command.arg(RUN_OPTION).arg("exec \"$@\"").arg(SHELL).args(&context.arguments);
        }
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
