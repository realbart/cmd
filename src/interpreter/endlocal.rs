//! The `ENDLOCAL` command.

use super::{help, session::Session};

pub fn run(session: &mut Session, rest: &[u8]) -> std::io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"ENDLOCAL");
    }
    session.end_scope();
    Ok(())
}
