//! The internal commands.

use super::{batch, execute, labels, paths};
use super::session::Session;
use crate::command_line::without_echo_suppression;
use crate::drives::PathError;
use crate::text::fold;
use crate::virtual_path::split_drive;
use std::io;

/// End a command name in front of its arguments, as in `echo.` or `cd\`.
const NAME_ENDS: &[u8] = b" \t,;=.:/\\([+\"";

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

/// Runs `text` if it is an internal command; returns whether it was one.
pub fn run(session: &mut Session, text: &[u8]) -> io::Result<bool> {
    let text = without_echo_suppression(text);
    if let &[drive, b':'] = text.trim_ascii_end() {
        if drive.is_ascii_alphabetic() {
            switch_drive(session, char::from(drive));
            return Ok(true);
        }
    }
    let end = text.iter().position(|byte| NAME_ENDS.contains(byte)).unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    match fold(name).as_slice() {
        b"ECHO" => echo(session, rest)?,
        b"SET" => set(session, rest)?,
        b"CD" | b"CHDIR" => change_directory(session, rest)?,
        b"EXIT" => exit(session, rest),
        b"REM" => {}
        b"CALL" => call(session, rest)?,
        b"SHIFT" => shift(session, rest),
        b"GOTO" => goto(session, rest),
        b"SETLOCAL" => setlocal(session, rest),
        b"ENDLOCAL" => session.end_scope(),
        _ => return Ok(false),
    }
    Ok(true)
}

fn echo(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    // The character after `echo` only separates it from the message.
    let (separator, message) = match rest.split_first() {
        Some((&separator, message)) => (separator, message),
        None => (b' ', rest),
    };
    if matches!(separator, b' ' | b'\t') {
        match fold(message.trim_ascii()).as_slice() {
            b"" => {
                let state = if session.echo { "on" } else { "off" };
                return session.print(format!("ECHO is {state}.\n").as_bytes());
            }
            b"ON" => session.echo = true,
            b"OFF" => session.echo = false,
            _ => return session.print(&[message, b"\n"].concat()),
        }
        return Ok(());
    }
    session.print(&[message, b"\n"].concat())
}

fn set(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii_start();
    if argument.starts_with(b"/") {
        session.fail("SET /A and SET /P are not supported yet.");
        return Ok(());
    }
    // `set "name=value"`: the outer quotes are not part of either.
    let argument = match argument.strip_prefix(b"\"") {
        Some(quoted) => match quoted.iter().rposition(|&byte| byte == b'"') {
            Some(last) => &quoted[..last],
            None => quoted,
        },
        None => argument,
    };
    match argument.iter().position(|&byte| byte == b'=') {
        Some(0) => session.fail(SYNTAX_ERROR),
        Some(equals) => session.set_variable(&argument[..equals], &argument[equals + 1..]),
        None => return list_variables(session, argument),
    }
    Ok(())
}

fn list_variables(session: &mut Session, prefix: &[u8]) -> io::Result<()> {
    let wanted = fold(prefix);
    let mut listing = Vec::new();
    for (name, value) in session.variables.iter() {
        if fold(name).starts_with(&wanted) {
            listing.extend([name, b"=", value, b"\n"].concat());
        }
    }
    if listing.is_empty() && !prefix.is_empty() {
        let prefix = String::from_utf8_lossy(prefix);
        session.fail(&format!("Environment variable {prefix} not defined"));
        return Ok(());
    }
    session.print(&listing)
}

fn switch_drive(session: &mut Session, drive: char) {
    session.set_status(0);
    let switched = session.drives.switch(drive);
    after_path_change(session, switched);
}

/// `CD [/D] [path]`, or with only a drive or nothing, shows a directory.
fn change_directory(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    session.set_status(0);
    let (argument, switch) = split_drive_switch(rest);
    let typed = match paths::without_quotes(argument) {
        Ok(typed) => typed,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let shown = match split_drive(&typed) {
        (None, "") => Ok(session.drives.current()),
        (Some(drive), "") if !switch => session.drives.directory_on(drive),
        _ => {
            let changed = session.drives.change_directory(&typed, switch);
            after_path_change(session, changed);
            return Ok(());
        }
    };
    match shown {
        Ok(directory) => session.print(format!("{directory}\n").as_bytes())?,
        Err(error) => session.fail(&error.to_string()),
    }
    Ok(())
}

fn after_path_change(session: &mut Session, result: Result<(), PathError>) {
    match result {
        Ok(()) => session.update_current_directory(),
        Err(error) => session.fail(&error.to_string()),
    }
}

/// The path of `CD`, and whether `/D` asks to change the drive as well.
fn split_drive_switch(rest: &[u8]) -> (&[u8], bool) {
    let argument = rest.trim_ascii();
    match argument.strip_prefix(b"/d").or_else(|| argument.strip_prefix(b"/D")) {
        Some(after) if after.first().is_none_or(u8::is_ascii_whitespace) => {
            (after.trim_ascii_start(), true)
        }
        _ => (argument, false),
    }
}

/// `EXIT [/B] [status]`; without a number the last status is kept.
fn exit(session: &mut Session, rest: &[u8]) {
    let mut argument = rest.trim_ascii();
    let mut leave_batch = false;
    if let Some(after) = argument.strip_prefix(b"/b").or_else(|| argument.strip_prefix(b"/B")) {
        argument = after.trim_ascii_start();
        leave_batch = session.batch_depth > 0;
    }
    let status = std::str::from_utf8(argument).ok().and_then(|text| text.parse().ok());
    let status = status.unwrap_or(session.status());
    if leave_batch {
        session.set_status(status);
        session.set_command_succeeded(status == 0);
        session.leave_batch();
    } else {
        session.end(status);
    }
}

/// `CALL command`: runs the command, where a batch file returns to the caller.
/// `CALL :label args` runs a label of the running batch file as a subroutine.
fn call(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let command = rest.trim_ascii_start();
    if command.starts_with(b":") {
        if session.batch_depth == 0 {
            session.fail("CALL to a label is not supported outside a batch file.");
        } else {
            let label = labels::name(command);
            batch::call_label(session, label, &command[label.len() + 1..]);
        }
        return Ok(());
    }
    execute::run_text(session, command)
}

/// `GOTO label` moves to a label of the running batch file; `GOTO :EOF` leaves it.
/// Outside a batch file it reports nothing: a label is ignored, and a missing
/// one only sets the error level.
fn goto(session: &mut Session, rest: &[u8]) {
    let label = labels::name(rest);
    if session.batch_depth == 0 {
        if label.is_empty() {
            session.set_status(1);
            session.set_command_succeeded(false);
        }
        return;
    }
    if label.is_empty() {
        return session.fail(SYNTAX_ERROR);
    }
    if fold(label) == b"EOF" && rest.trim_ascii_start().starts_with(b":") {
        session.leave_batch();
    } else {
        session.request_jump(label);
    }
}

/// `SHIFT [/n]`: moves the parameters of the running batch file down, from `%n` on.
fn shift(session: &mut Session, rest: &[u8]) {
    let from = match rest.trim_ascii() {
        [b'/', digit @ b'0'..=b'9'] => usize::from(digit - b'0'),
        _ => 0,
    };
    if let Some(arguments) = session.arguments.last_mut() {
        arguments.shift(from);
    }
}

/// `SETLOCAL [ENABLEDELAYEDEXPANSION | DISABLEDELAYEDEXPANSION]`.
fn setlocal(session: &mut Session, rest: &[u8]) {
    session.begin_scope();
    if session.batch_depth == 0 {
        return;
    }
    for word in rest.split(|byte| byte.is_ascii_whitespace()) {
        match fold(word).as_slice() {
            b"ENABLEDELAYEDEXPANSION" => session.delayed_expansion = true,
            b"DISABLEDELAYEDEXPANSION" => session.delayed_expansion = false,
            _ => {}
        }
    }
}
