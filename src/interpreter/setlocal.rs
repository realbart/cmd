//! The `SETLOCAL` command.

use super::help;
use super::session::Session;
use crate::text::fold;

pub(super) const HELP_TEXT: &[u8] =
    b"SETLOCAL [ENABLEDELAYEDEXPANSION | DISABLEDELAYEDEXPANSION]\n\
ENDLOCAL\n\
\n\
Inside a batch file, localizes environment variables, the current drive's\n\
directory, changed-variable state and delayed expansion. ENDLOCAL restores the\n\
innermost scope owned by the same batch depth. A batch ending restores any\n\
unmatched scopes.\n\
\n\
  ENABLEDELAYEDEXPANSION   Enable delayed %/! expansion in the new scope.\n\
  DISABLEDELAYEDEXPANSION  Disable delayed expansion in the new scope.\n\
\n\
Outside a batch file these commands have no effect. Invalid and duplicate\n\
options, extension options, and directories of non-current drives remain open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> std::io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"SETLOCAL");
    }
    session.begin_scope();
    if session.batch_depth == 0 {
        return Ok(());
    }
    for word in rest.split(|byte| byte.is_ascii_whitespace()) {
        match fold(word).as_slice() {
            b"ENABLEDELAYEDEXPANSION" => session.delayed_expansion = true,
            b"DISABLEDELAYEDEXPANSION" => session.delayed_expansion = false,
            _ => {}
        }
    }
    Ok(())
}
