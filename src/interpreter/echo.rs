//! The `ECHO` command.

use super::session::Session;
use crate::text::fold;
use std::io;

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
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
