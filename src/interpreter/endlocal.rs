//! The `ENDLOCAL` command.

use super::session::Session;

pub fn run(session: &mut Session) {
    session.end_scope();
}
