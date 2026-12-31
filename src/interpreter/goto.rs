//! The `GOTO` command.

use super::{help, labels, session::Session};
use crate::text::fold;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"GOTO label\n\
\n\
Continues a batch file at the first case-insensitive whole-name label.\n\
\n\
  label  Target text after a leading colon; colon itself is optional.\n\
  :EOF   Leave the running batch file while preserving its error level.\n\
\n\
A named target outside a batch file has no effect.\n\
\n\
Duplicate-label precedence, backwards-loop edge cases, and malformed forms\n\
remain open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> std::io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"GOTO");
    }
    let label = labels::name(rest);
    if session.batch_depth == 0 {
        if label.is_empty() {
            session.set_status(1);
            session.set_command_succeeded(false);
        }
        return Ok(());
    }
    if label.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    if fold(label) == b"EOF" && rest.trim_ascii_start().starts_with(b":") {
        session.leave_batch();
    } else {
        session.request_jump(label);
    }
    Ok(())
}
