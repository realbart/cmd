//! The `ECHO` command.

use super::help;
use super::session::Session;
use crate::text::fold;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"ECHO [ON | OFF | text]\n\
ECHO.\n\
\n\
Displays text, reports the current echo state, or changes command echo.\n\
\n\
  ON       Enable command echo for following batch lines.\n\
  OFF      Disable command echo for following batch lines.\n\
  text     Write the text exactly as received, including separatorless forms.\n\
  ECHO.    Write an empty line.\n\
\n\
Successful ECHO commands preserve the previous error level.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"ECHO");
    }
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
