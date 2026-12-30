//! Starting host programs.

use super::batch;
use super::programs::{self, Missing};
use super::session::Session;
use super::{RUN_OPTION, SHELL, SHELL_EXECUTABLE};
use crate::command_line::without_echo_suppression;
use crate::platform;
use std::io;
use std::process::Command;

/// The `ERRORLEVEL` of cmd.exe for a command that does not exist.
const NOT_RECOGNIZED: i32 = 9009;
const ACCESS_DENIED: &str = "Access is denied.";

pub fn run(session: &mut Session, text: &[u8]) {
    let text = without_echo_suppression(text);
    let words = split_words(text);
    let tail = text.iter().position(|byte| matches!(byte, b' ' | b'\t')).map_or(&[][..], |end| &text[end..]);
    let Some((program, arguments)) = words.split_first() else {
        return;
    };
    let file = match programs::find(session, program) {
        Ok(file) | Err(Missing::NotExecutable(file)) if batch::is_batch_file(&file) => {
            return batch::run(session, &file, program, tail);
        }
        Ok(file) => file,
        Err(Missing::NotFound) => return not_recognized(session, program),
        Err(Missing::NotExecutable(_)) => return session.fail(ACCESS_DENIED),
        Err(Missing::Path(error)) => return session.fail(&error.to_string()),
        Err(Missing::InvalidPath) => return session.fail("PATH contains non-UTF-8 bytes."),
    };
    let mut command = Command::new(&file);
    // Programs that serve several names look for theirs as it is on disk.
    if let Some(name) = file.file_name() {
        platform::set_program_name(&mut command, name);
    }
    command.args(arguments.iter().map(|argument| platform::to_os(argument)));
    if let Err(error) = session.apply_environment(&mut command) {
        return session.fail(error);
    }
    match run_native(session, &mut command) {
        Ok(status) => {
            session.set_status(status);
            session.set_command_succeeded(status == 0);
        }
        Err(error) => report(session, program, &error),
    }
    if let Some(status) = platform::end_requested() {
        session.end(status);
    }
}

/// Runs a native program, using the system shell only for an unrecognized format.
pub(super) fn run_native(session: &Session, command: &mut Command) -> io::Result<i32> {
    match platform::run_in_foreground(command) {
        Err(error) if platform::needs_shell(&error) => {
            let mut shell = Command::new(SHELL_EXECUTABLE);
            shell
                .arg(RUN_OPTION)
                .arg("exec \"$@\"")
                .arg(SHELL)
                .arg(command.get_program())
                .args(command.get_args());
            session.apply_environment(&mut shell).map_err(io::Error::other)?;
            platform::run_in_foreground(&mut shell)
        }
        result => result,
    }
}

fn not_recognized(session: &mut Session, program: &[u8]) {
    let program = String::from_utf8_lossy(program);
    session.fail(&format!(
        "'{program}' is not recognized as an internal or external command,\n\
         operable program or batch file."
    ));
    session.set_status(NOT_RECOGNIZED);
}

fn report(session: &mut Session, program: &[u8], error: &io::Error) {
    match error.kind() {
        io::ErrorKind::NotFound => not_recognized(session, program),
        io::ErrorKind::PermissionDenied => session.fail(ACCESS_DENIED),
        _ => session.fail(&error.to_string()),
    }
}

/// Splits a command into the arguments of a host program: blanks separate, quotes
/// group and are removed, and `\"` is a literal quote.
fn split_words(text: &[u8]) -> Vec<Vec<u8>> {
    let mut words = Vec::new();
    let mut word: Option<Vec<u8>> = None;
    let mut quoted = false;
    let mut bytes = text.iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        match byte {
            b' ' | b'\t' if !quoted => words.extend(word.take()),
            b'"' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            b'\\' if bytes.next_if_eq(&b'"').is_some() => word.get_or_insert_default().push(b'"'),
            _ => word.get_or_insert_default().push(byte),
        }
    }
    words.extend(word);
    words
}
