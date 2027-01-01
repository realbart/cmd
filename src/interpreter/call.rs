//! The `CALL` command.

use super::session::Session;
use super::{batch, execute, help, labels};
use crate::command_line::parse;
use crate::expansion::{expand, Source};
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"CALL command\n\
CALL :label [arguments]\n\
\n\
Runs command text in the current interpreter.\n\
\n\
  command    Command or batch command line to run.\n\
  :label     Inside a batch, enter this subroutine label.\n\
  arguments  New positional parameters for the called label.\n\
\n\
A called label returns after EXIT /B or GOTO :EOF and has its own argument list\n\
and SETLOCAL scope.\n\
\n\
Missing external or batch targets, recursion limits, quoting and redirection\n\
details, parameter modifiers, and CALL outside a batch remain open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let command = rest.trim_ascii_start();
    if command.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"CALL");
    }
    if command.starts_with(b":") {
        if session.batch_depth == 0 {
            session.fail("CALL to a label is not supported outside a batch file.");
        } else {
            let label = labels::name(command);
            batch::call_label(session, label, &command[label.len() + 1..]);
        }
        return Ok(());
    }
    let expanded = match expand(command, &session.variables, Source::CommandLine) {
        Ok(expanded) => expanded,
        Err(_) => {
            session.fail("Parameter modifiers are not supported in CALL command text.");
            return Ok(());
        }
    };
    let node = match parse(&expanded) {
        Ok(Some(node)) => node,
        Ok(None) => return Ok(()),
        Err(_) => {
            session.fail("The syntax of the command is incorrect.");
            return Ok(());
        }
    };
    execute::run(session, &node)
}
