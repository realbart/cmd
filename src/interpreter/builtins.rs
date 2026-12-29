//! The internal commands.

use super::paths;
use super::session::Session;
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
        _ => return Ok(false),
    }
    Ok(true)
}

/// `@` hides a line in a batch file; at a prompt it has no effect.
pub fn without_echo_suppression(mut text: &[u8]) -> &[u8] {
    while let [b'@' | b' ' | b'\t', rest @ ..] = text {
        text = rest;
    }
    text
}

fn echo(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    session.status = 0;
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
    session.status = 0;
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
    session.status = 0;
    let switched = session.drives.switch(drive);
    after_path_change(session, switched);
}

/// `CD [/D] [path]`, or with only a drive or nothing, shows a directory.
fn change_directory(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    session.status = 0;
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
    if let Some(after) = argument.strip_prefix(b"/b").or_else(|| argument.strip_prefix(b"/B")) {
        argument = after.trim_ascii_start();
    }
    let status = std::str::from_utf8(argument).ok().and_then(|text| text.parse().ok());
    session.end(status.unwrap_or(session.status));
}
