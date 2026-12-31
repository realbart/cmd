//! The `SHIFT` command.

use super::{help, session::Session};

pub(super) const HELP_TEXT: &[u8] = b"SHIFT [/n]\n\
\n\
Moves later batch parameters down into the visible positions.\n\
\n\
  no option  Shift the complete parameter list from the first parameter.\n\
  /0 ... /9  Keep earlier positions and shift starting at that index.\n\
\n\
Outside a batch file the command has no effect.\n\
\n\
Invalid-option errors and exhausted-argument edge cases are still open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> std::io::Result<()> {
    let option = rest.trim_ascii();
    if option.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"SHIFT");
    }
    let from = match option {
        [] => 0,
        [b'/', digit @ b'0'..=b'9'] => usize::from(digit - b'0'),
        _ => {
            session.fail("Invalid parameter to SHIFT command");
            return Ok(());
        }
    };
    if let Some(arguments) = session.arguments.last_mut() {
        arguments.shift(from);
    }
    Ok(())
}
