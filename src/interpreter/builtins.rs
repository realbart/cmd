//! The internal commands.

use super::session::Session;
use crate::platform;
use crate::text::fold;
use std::env;
use std::io;

/// End a command name in front of its arguments, as in `echo.` or `cd\`.
const NAME_ENDS: &[u8] = b" \t,;=.:/\\([+\"";

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";
const PATH_NOT_FOUND: &str = "The system cannot find the path specified.";

/// Runs `text` if it is an internal command; returns whether it was one.
pub fn run(session: &mut Session, text: &[u8]) -> io::Result<bool> {
    let text = without_echo_suppression(text);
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

fn change_directory(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    session.status = 0;
    let mut argument = rest.trim_ascii();
    // There are no drives yet, so `/d` changes nothing.
    if let Some(after) = argument.strip_prefix(b"/d").or_else(|| argument.strip_prefix(b"/D")) {
        if after.first().is_none_or(u8::is_ascii_whitespace) {
            argument = after.trim_ascii_start();
        }
    }
    let path: Vec<u8> = argument
        .iter()
        .filter(|&&byte| byte != b'"')
        .map(|&byte| if byte == b'\\' { b'/' } else { byte })
        .collect();
    if path.is_empty() {
        let directory = platform::into_bytes(env::current_dir()?.into_os_string());
        return session.print(&[&directory[..], b"\n"].concat());
    }
    if env::set_current_dir(platform::to_os(&path)).is_err() {
        session.fail(PATH_NOT_FOUND);
    }
    Ok(())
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
