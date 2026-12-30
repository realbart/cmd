//! The temporary shell-based command forms and direct native programs.

use super::{Context, KEEP_OPTION, RUN_OPTION};
use crate::platform;
use std::ffi::OsString;
use std::io;
use std::process::Command;

const SHELL: &str = "sh";
const FALLBACK_SHELL: &str = "/bin/sh";
const INTERACTIVE_SHELL: &str = "sh -i";
const CANNOT_EXECUTE: i32 = 126;

pub fn run(context: &Context) -> io::Result<i32> {
    match context.arguments.split_first() {
        Some((first, _)) if first == RUN_OPTION || first == KEEP_OPTION => {
            platform::run_in_foreground(&mut shell_command(context))
        }
        Some((program, arguments)) => run_program(program, arguments),
        None => unreachable!("a session is handled by the prompt"),
    }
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
        _ => unreachable!("only -c and -k use a shell command"),
    }
    command
}

fn run_program(program: &OsString, arguments: &[OsString]) -> io::Result<i32> {
    let mut command = Command::new(program);
    command.args(arguments);
    match platform::run_in_foreground(&mut command) {
        Err(error) if platform::needs_shell(&error) => {
            let mut shell = Command::new(FALLBACK_SHELL);
            shell.arg(RUN_OPTION).arg("exec \"$@\"").arg(SHELL).arg(program).args(arguments);
            platform::run_in_foreground(&mut shell)
        }
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            eprintln!("bat: cannot run {}: {error}", program.to_string_lossy());
            Ok(CANNOT_EXECUTE)
        }
        result => result,
    }
}

/// Extends a script so that a new shell takes over after it, which keeps the
/// directory and the exported variables.
fn stay_after(mut script: OsString, interactive: bool) -> OsString {
    script.push("\nexec ");
    script.push(if interactive { INTERACTIVE_SHELL } else { SHELL });
    script
}
