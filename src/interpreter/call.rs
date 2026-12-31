//! The `CALL` command.

use super::session::Session;
use super::{batch, execute, labels};
use std::io;

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let command = rest.trim_ascii_start();
    if command.starts_with(b":") {
        if session.batch_depth == 0 {
            session.fail("CALL to a label is not supported outside a batch file.");
        } else {
            let label = labels::name(command);
            batch::call_label(session, label, &command[label.len() + 1..]);
        }
        return Ok(());
    }
    execute::run_text(session, command)
}
