//! Interactive answers requested by built-in commands.

use super::reader::{self, Input};
use super::session::Session;
use crate::platform;
use std::io;

pub(crate) fn confirm(session: &Session, prompt: &[u8]) -> io::Result<bool> {
    session.print(prompt)?;
    let mut input = platform::standard_input();
    let Input::Line(answer) = reader::read_line(&mut input)? else {
        return Ok(false);
    };
    Ok(answer.trim_ascii().eq_ignore_ascii_case(b"Y")
        || answer.trim_ascii().eq_ignore_ascii_case(b"YES"))
}

pub(crate) fn wait(session: &Session, prompt: &[u8]) -> io::Result<()> {
    session.print(prompt)?;
    let mut input = platform::standard_input();
    let _ = reader::read_line(&mut input)?;
    Ok(())
}
