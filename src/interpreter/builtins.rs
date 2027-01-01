//! Dispatching the internal commands by name.

use super::session::Session;
use super::{
    call, cd, copy, del, dir, doskey, echo, endlocal, goto, md, mklink, move_, prompt, r#exit, rd,
    rem, ren, set, setlocal, shift, type_,
};
use crate::command_line::without_echo_suppression;
use crate::text::fold;
use std::io;

/// End a command name in front of its arguments, as in `echo.` or `cd\`.
const NAME_ENDS: &[u8] = b" \t,;=.:/\\([+\"";

/// Runs `text` if it is an internal command; returns whether it was one.
pub fn run(session: &mut Session, text: &[u8]) -> io::Result<bool> {
    let text = without_echo_suppression(text);
    if let &[drive, b':'] = text.trim_ascii_end() {
        if drive.is_ascii_alphabetic() {
            cd::switch_drive(session, char::from(drive));
            return Ok(true);
        }
    }
    let end = text
        .iter()
        .position(|byte| NAME_ENDS.contains(byte))
        .unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    match fold(name).as_slice() {
        b"ECHO" => echo::run(session, rest)?,
        b"SET" => set::run(session, rest)?,
        b"PROMPT" => prompt::run(session, rest)?,
        b"CD" | b"CHDIR" => cd::run(session, rest)?,
        b"EXIT" => r#exit::run(session, rest)?,
        b"REM" => rem::run(session, rest)?,
        b"CALL" => call::run(session, rest)?,
        b"SHIFT" => shift::run(session, rest)?,
        b"GOTO" => goto::run(session, rest)?,
        b"SETLOCAL" => setlocal::run(session, rest)?,
        b"ENDLOCAL" => endlocal::run(session, rest)?,
        b"TYPE" => type_::run(session, rest)?,
        b"DIR" => dir::run(session, rest)?,
        b"DEL" | b"ERASE" => del::run(session, rest)?,
        b"DOSKEY" => doskey::run(session, rest)?,
        b"MOVE" => move_::run(session, rest)?,
        b"COPY" => copy::run(session, rest)?,
        b"REN" | b"RENAME" => ren::run(session, rest)?,
        b"MD" | b"MKDIR" => md::run(session, rest)?,
        b"RD" | b"RMDIR" => rd::run(session, rest)?,
        b"MKLINK" => mklink::run(session, rest)?,
        _ => return Ok(false),
    }
    Ok(true)
}
