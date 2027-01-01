//! Running batch files: their lines run in the session, with parameters.

use super::reader::{self, Input};
use super::session::Session;
use super::{labels, repl};
use crate::expansion::Arguments;
use std::fs;
use std::io;
use std::path::Path;

/// Keeps recursion from exhausting the stack.
const MAX_DEPTH: usize = 256;

/// A file that is not a native program is a batch file when it is named like one.
pub fn is_batch_file(file: &Path) -> bool {
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["bat", "cmd"]
                .iter()
                .any(|batch| extension.eq_ignore_ascii_case(batch))
        })
}

/// Runs `file`, typed as `name` and followed by `tail`, and returns at its end or
/// at `EXIT /B`.
pub fn run(session: &mut Session, file: &Path, name: &[u8], tail: &[u8]) {
    let resolved_zero = session.drives.shown_native(file).map(String::into_bytes);
    match fs::read(file) {
        Ok(bytes) => run_text(
            session,
            without_carriage_returns(&bytes),
            0,
            name,
            tail,
            resolved_zero,
        ),
        Err(error) => session.fail(&error.to_string()),
    }
}

/// `CALL :label tail`: runs the lines after the label as a subroutine of the
/// running batch file, with its own parameters, and returns where it was called.
pub fn call_label(session: &mut Session, label: &[u8], tail: &[u8]) {
    let Some(text) = session.batch_sources.last().cloned() else {
        return session.fail("CALL to a label needs a running batch file.");
    };
    match labels::find(&text, label) {
        Some(start) => {
            let resolved_zero = session.arguments.last().and_then(Arguments::resolved_zero);
            run_text(
                session,
                text,
                start,
                &[b":", label].concat(),
                tail,
                resolved_zero,
            )
        }
        None => session.fail(&missing_label(label)),
    }
}

fn missing_label(label: &[u8]) -> String {
    format!(
        "The system cannot find the batch label specified - {}",
        String::from_utf8_lossy(label)
    )
}

/// Runs `text` from byte `start` on, as `name` followed by `tail`.
fn run_text(
    session: &mut Session,
    text: Vec<u8>,
    start: u64,
    name: &[u8],
    tail: &[u8],
    resolved_zero: Option<Vec<u8>>,
) {
    if session.batch_depth >= MAX_DEPTH {
        return session.fail("The batch files are nested too deep.");
    }
    let mut input = io::Cursor::new(text.clone());
    input.set_position(start);
    session.batch_depth += 1;
    session
        .arguments
        .push(Arguments::parse(name, tail).with_resolved_zero(resolved_zero));
    session.batch_sources.push(text);
    let result = run_lines(session, &mut input);
    session.end_scopes_of_batch();
    session.batch_sources.pop();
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
                    session.fail(&missing_label(&label));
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
