//! Running batch files: their lines run in the session, with parameters.

use super::reader::{self, Input};
use super::{labels, repl};
use super::session::Session;
use crate::expansion::Arguments;
use std::fs;
use std::io;
use std::path::Path;

/// Keeps recursion from exhausting the stack.
const MAX_DEPTH: usize = 100;

/// A file that is not a native program is a batch file when it is named like one.
pub fn is_batch_file(file: &Path) -> bool {
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| ["bat", "cmd"].iter().any(|batch| extension.eq_ignore_ascii_case(batch)))
}

/// Runs `file`, typed as `name` and followed by `tail`, and returns at its end or
/// at `EXIT /B`.
pub fn run(session: &mut Session, file: &Path, name: &[u8], tail: &[u8]) {
    if session.batch_depth >= MAX_DEPTH {
        return session.fail("The batch files are nested too deep.");
    }
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) => return session.fail(&error.to_string()),
    };
    let mut input = io::Cursor::new(without_carriage_returns(&bytes));
    session.batch_depth += 1;
    session.arguments.push(Arguments::parse(name, tail));
    let result = run_lines(session, &mut input);
    session.end_scopes_of_batch();
    session.arguments.pop();
    session.batch_depth -= 1;
    session.finish_batch();
    if let Err(error) = result {
        session.fail(&error.to_string());
    }
}

/// Runs the lines in turn, moving to a label when `GOTO` asks for it.
fn run_lines(session: &mut Session, input: &mut io::Cursor<Vec<u8>>) -> io::Result<()> {
    while !session.has_ended() {
        let Input::Line(line) = reader::read_line(input)? else {
            break;
        };
        if labels::is_label(&line) {
            continue;
        }
        repl::run_command(session, input, line, false, true)?;
        if let Some(label) = session.take_jump() {
            match labels::find(input.get_ref(), &label) {
                Some(position) => input.set_position(position),
                None => {
                    session.fail(&format!(
                        "The system cannot find the batch label specified - {}",
                        String::from_utf8_lossy(&label)
                    ));
                    session.leave_batch();
                }
            }
        }
    }
    Ok(())
}

fn without_carriage_returns(bytes: &[u8]) -> Vec<u8> {
    let mut text = Vec::with_capacity(bytes.len());
    for (index, &byte) in bytes.iter().enumerate() {
        if byte != b'\r' || bytes.get(index + 1) != Some(&b'\n') {
            text.push(byte);
        }
    }
    text
}
