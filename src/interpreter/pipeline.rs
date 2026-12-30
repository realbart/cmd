//! Running the parts of a pipe at the same time, each in a copy of `bat`, so
//! that none of them can change the session.

use super::execute;
use super::session::Session;
use crate::command_line::Node;
use crate::platform::{self, Handles};
use std::io;
use std::os::fd::OwnedFd;

const STANDARD_INPUT: u8 = 0;
const STANDARD_OUTPUT: u8 = 1;

/// The status of the pipe is that of its last part.
pub fn run(session: &mut Session, parts: &[Node]) -> io::Result<()> {
    if parts.len() > platform::MAX_CHILDREN {
        session.fail("The pipeline has too many parts.");
        return Ok(());
    }
    let _terminal = platform::TerminalGuard::capture();
    let _signals = platform::guard_signals()?;
    let mut copies = Vec::new();
    let started = start(session, parts, &mut copies);
    for copy in copies {
        let status = platform::wait_for(copy)?;
        session.set_status(status);
        session.set_command_succeeded(status == 0);
    }
    if let Some(status) = platform::end_requested() {
        session.end(status);
    }
    started
}

fn start(session: &mut Session, parts: &[Node], copies: &mut Vec<i32>) -> io::Result<()> {
    let mut input = None;
    for (index, part) in parts.iter().enumerate() {
        let (next_input, output) = if index + 1 < parts.len() {
            let (reader, writer) = platform::pipe()?;
            (Some(reader), Some(writer))
        } else {
            (None, None)
        };
        match platform::fork()? {
            Some(copy) => copies.push(copy),
            None => {
                // Keeping it open would hide from this part that its reader has gone.
                drop(next_input);
                platform::exit_copy(run_part(session, part, input, output));
            }
        }
        input = next_input;
    }
    Ok(())
}

/// Runs one part in its copy and returns the exit status for that.
fn run_part(
    session: &mut Session,
    part: &Node,
    input: Option<OwnedFd>,
    output: Option<OwnedFd>,
) -> i32 {
    session.set_status(0);
    session.set_command_succeeded(true);
    let result = connect(input, output).and_then(|_handles| execute::run_node(session, part));
    match result {
        Ok(()) => session.exit_status(),
        // Nobody is left to read the output.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 1,
        Err(error) => {
            session.fail(&error.to_string());
            session.status()
        }
    }
}

fn connect(input: Option<OwnedFd>, output: Option<OwnedFd>) -> io::Result<Handles> {
    let mut handles = Handles::default();
    for (handle, end) in [(STANDARD_INPUT, input), (STANDARD_OUTPUT, output)] {
        if let Some(end) = end {
            handles.connect(handle, &end)?;
        }
    }
    Ok(handles)
}
