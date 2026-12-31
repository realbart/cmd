//! The `SET` command.

use super::session::Session;
use crate::text::fold;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii_start();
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
