//! The `GOTO` command.

use super::labels;
use super::session::Session;
use crate::text::fold;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub fn run(session: &mut Session, rest: &[u8]) {
    let label = labels::name(rest);
    if session.batch_depth == 0 {
        if label.is_empty() {
            session.set_status(1);
            session.set_command_succeeded(false);
        }
        return;
    }
    if label.is_empty() {
        return session.fail(SYNTAX_ERROR);
    }
    if fold(label) == b"EOF" && rest.trim_ascii_start().starts_with(b":") {
        session.leave_batch();
    } else {
        session.request_jump(label);
    }
}
