//! The `SET` command.

use super::help;
use super::session::Session;
use crate::text::fold;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"SET [prefix]\n\
SET name=value\n\
SET \"name=value\"\n\
SET name=\n\
\n\
Lists, defines or removes case-insensitive environment variables.\n\
\n\
  prefix       List variables whose names start with prefix.\n\
  name=value   Define or replace a value.\n\
  \"name=value\" Same assignment with spaces and operators protected by quotes.\n\
  name=        Remove the variable.\n\
\n\
Successful SET commands preserve error level.\n\
\n\
SET /A and SET /P are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii_start();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"SET");
    }
    if argument.starts_with(b"/") {
        session.fail("SET /A and SET /P are not supported yet.");
        return Ok(());
    }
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
