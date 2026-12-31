//! The `EXIT` command.

use super::session::Session;

pub fn run(session: &mut Session, rest: &[u8]) {
    let mut argument = rest.trim_ascii();
    let mut leave_batch = false;
    if let Some(after) = argument
        .strip_prefix(b"/b")
        .or_else(|| argument.strip_prefix(b"/B"))
    {
        argument = after.trim_ascii_start();
        leave_batch = session.batch_depth > 0;
    }
    let status = std::str::from_utf8(argument)
        .ok()
        .and_then(|text| text.parse().ok());
    let status = status.unwrap_or(session.status());
    if leave_batch {
        session.set_status(status);
        session.set_command_succeeded(status == 0);
        session.leave_batch();
    } else {
        session.end(status);
    }
}
