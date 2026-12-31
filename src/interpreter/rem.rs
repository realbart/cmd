//! The `REM` command.

use super::{help, session::Session};

pub(super) const HELP_TEXT: &[u8] = b"REM text\n\
\n\
Treats the remainder of the physical command line as a comment.\n\
\n\
  text  Ignored comment text, including operators and carets.\n\
\n\
REM preserves the previous error level. The complete argument /? is reserved\n\
for this help page; other text beginning with /? remains comment text.\n\
\n\
Operator behavior without a command-name delimiter and additional stream and\n\
batch-continuation edge cases remain open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> std::io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        help::show(session, b"REM")
    } else {
        Ok(())
    }
}
