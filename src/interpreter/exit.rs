//! The `EXIT` command.

use super::help;
use super::session::Session;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"EXIT [/B] [status]\n\
\n\
Ends the interpreter or, with /B, the current batch file.\n\
\n\
  /B      Leave the current batch file instead of ending the interpreter.\n\
  status  Exit status to set; the current error level is kept when omitted.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let mut argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        help::show(session, b"EXIT")?;
        return Ok(());
    }
    let mut leave_batch = false;
    if let Some(after) = argument
        .strip_prefix(b"/b")
        .or_else(|| argument.strip_prefix(b"/B"))
    {
        argument = after.trim_ascii_start();
        leave_batch = session.batch_depth > 0;
    }
    let status = if argument.is_empty() {
        session.status()
    } else {
        std::str::from_utf8(argument)
            .ok()
            .and_then(|text| text.parse::<i64>().ok())
            .map_or(0, |status| status as i32)
    };
    if leave_batch {
        session.set_status(status);
        session.set_command_succeeded(status == 0);
        session.leave_batch();
    } else {
        session.end(status);
    }
    Ok(())
}
