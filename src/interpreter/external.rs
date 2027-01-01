//! Starting host programs.

use super::batch;
use super::programs::{self, Missing};
use super::session::Session;
use super::{RUN_OPTION, SHELL, SHELL_EXECUTABLE};
use crate::command_line::without_echo_suppression;
use crate::module_file;
use crate::platform;
use std::fs;
use std::io;
use std::process::Command;

/// The `ERRORLEVEL` of cmd.exe for a command that does not exist.
const NOT_RECOGNIZED: i32 = 9009;
const ACCESS_DENIED: &str = "Access is denied.";

pub fn run(session: &mut Session, text: &[u8]) {
    let text = without_echo_suppression(text);
    let words = split_words(text);
    let tail = text
        .iter()
        .position(|byte| matches!(byte, b' ' | b'\t'))
        .map_or(&[][..], |end| &text[end..]);
    let Some((program, arguments)) = words.split_first() else {
        return;
    };
    let file = match programs::find(session, program) {
        Ok(file) | Err(Missing::NotExecutable(file)) if batch::is_batch_file(&file) => {
            return batch::run(session, &file, program, tail);
        }
        Ok(file) if is_help_module(session, &file) => {
            return run_help_module(session, program, &file, arguments);
        }
        Err(Missing::NotExecutable(file)) if is_help_module(session, &file) => {
            return run_help_module(session, program, &file, arguments);
        }
        Ok(file) if is_tree_module(session, &file) => {
            return run_tree_module(session, program, &file, arguments);
        }
        Err(Missing::NotExecutable(file)) if is_tree_module(session, &file) => {
            return run_tree_module(session, program, &file, arguments);
        }
        Ok(file) if is_doskey_module(session, &file) => {
            return run_doskey_module(session, program, &file, arguments);
        }
        Err(Missing::NotExecutable(file)) if is_doskey_module(session, &file) => {
            return run_doskey_module(session, program, &file, arguments);
        }
        Ok(file) if is_xcopy_module(session, &file) => {
            return run_xcopy_module(session, program, &file, arguments);
        }
        Err(Missing::NotExecutable(file)) if is_xcopy_module(session, &file) => {
            return run_xcopy_module(session, program, &file, arguments);
        }
        Ok(file) => file,
        Err(Missing::NotFound) => match find_command_module(session, program) {
            Some(file) if is_help_module(session, &file) => {
                return run_help_module(session, program, &file, arguments);
            }
            Some(file) if is_tree_module(session, &file) => {
                return run_tree_module(session, program, &file, arguments);
            }
            Some(file) if is_doskey_module(session, &file) => {
                return run_doskey_module(session, program, &file, arguments);
            }
            Some(file) if is_xcopy_module(session, &file) => {
                return run_xcopy_module(session, program, &file, arguments);
            }
            Some(file) => file,
            None => return not_recognized(session, program),
        },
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

fn find_command_module(session: &Session, program: &[u8]) -> Option<std::path::PathBuf> {
    if program.contains(&b'.') {
        return None;
    }
    let mut name = program.to_vec();
    name.extend_from_slice(b".exe");
    match programs::find(session, &name) {
        Ok(file)
            if is_trusted_help(session, &file)
                || is_trusted_tree(session, &file)
                || is_trusted_doskey(session, &file)
                || is_trusted_xcopy(session, &file) =>
        {
            Some(file)
        }
        Err(Missing::NotExecutable(file))
            if is_help_module(session, &file)
                || is_tree_module(session, &file)
                || is_doskey_module(session, &file)
                || is_xcopy_module(session, &file) =>
        {
            Some(file)
        }

        _ => None,
    }
}

fn is_help_module(session: &Session, file: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        session.is_dos_command_file(file)
            && crate::module_loader::is_loadable_help(file).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        is_trusted_help(session, file)
    }
}

fn is_trusted_help(session: &Session, file: &std::path::Path) -> bool {
    session.is_dos_command_file(file)
        && fs::read(file).is_ok_and(|contents| module_file::is_help(&contents))
}

fn is_tree_module(session: &Session, file: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        session.is_dos_command_file(file)
            && crate::module_loader::is_loadable_tree(file).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        is_trusted_tree(session, file)
    }
}

fn is_trusted_tree(session: &Session, file: &std::path::Path) -> bool {
    session.is_dos_command_file(file)
        && fs::read(file).is_ok_and(|contents| module_file::is_tree(&contents))
}

fn is_doskey_module(session: &Session, file: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        session.is_dos_command_file(file)
            && crate::module_loader::is_loadable_doskey(file).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        is_trusted_doskey(session, file)
    }
}

fn is_trusted_doskey(session: &Session, file: &std::path::Path) -> bool {
    session.is_dos_command_file(file)
        && fs::read(file).is_ok_and(|contents| module_file::is_doskey(&contents))
}

fn is_xcopy_module(session: &Session, file: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        session.is_dos_command_file(file)
            && crate::module_loader::is_loadable_xcopy(file).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        is_trusted_xcopy(session, file)
    }
}

fn is_trusted_xcopy(session: &Session, file: &std::path::Path) -> bool {
    session.is_dos_command_file(file)
        && fs::read(file).is_ok_and(|contents| module_file::is_xcopy(&contents))
}

#[cfg(unix)]
fn run_help_module(
    session: &mut Session,
    program: &[u8],
    file: &std::path::Path,
    arguments: &[Vec<u8>],
) {
    match crate::module_loader::load_help_and_run(file, session, arguments) {
        Ok(status) => {
            session.set_status(status);
            session.set_command_succeeded(status == 0);
        }

        Err(error) => report(session, program, &error),
    }
}

#[cfg(unix)]
fn run_tree_module(
    session: &mut Session,
    program: &[u8],
    file: &std::path::Path,
    arguments: &[Vec<u8>],
) {
    match crate::module_loader::load_tree_and_run(file, session, arguments) {
        Ok(status) => {
            session.set_status(status);
            session.set_command_succeeded(status == 0);
        }

        Err(error) => report(session, program, &error),
    }
}

#[cfg(not(unix))]
fn run_tree_module(
    session: &mut Session,
    _program: &[u8],
    _file: &std::path::Path,
    _arguments: &[Vec<u8>],
) {
    session.fail("External command modules are not supported on this platform.");
}

#[cfg(unix)]
fn run_doskey_module(
    session: &mut Session,
    program: &[u8],
    file: &std::path::Path,
    arguments: &[Vec<u8>],
) {
    match crate::module_loader::load_doskey_and_run(file, session, arguments) {
        Ok(status) => {
            session.set_status(status);
            session.set_command_succeeded(status == 0);
        }

        Err(error) => report(session, program, &error),
    }
}

#[cfg(unix)]
fn run_xcopy_module(
    session: &mut Session,
    program: &[u8],
    file: &std::path::Path,
    arguments: &[Vec<u8>],
) {
    match crate::module_loader::load_xcopy_and_run(file, session, arguments) {
        Ok(status) => {
            session.set_status(status);
            session.set_command_succeeded(status == 0);
        }
        Err(error) => report(session, program, &error),
    }
}

#[cfg(not(unix))]
fn run_xcopy_module(
    session: &mut Session,
    _program: &[u8],
    _file: &std::path::Path,
    _arguments: &[Vec<u8>],
) {
    session.fail("External command modules are not supported on this platform.");
}

#[cfg(not(unix))]
fn run_doskey_module(
    session: &mut Session,
    _program: &[u8],
    _file: &std::path::Path,
    _arguments: &[Vec<u8>],
) {
    session.fail("External command modules are not supported on this platform.");
}

#[cfg(not(unix))]
fn run_help_module(
    session: &mut Session,
    _program: &[u8],
    _file: &std::path::Path,
    _arguments: &[Vec<u8>],
) {
    session.fail("External command modules are not supported on this platform.");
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
            session
                .apply_environment(&mut shell)
                .map_err(io::Error::other)?;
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
