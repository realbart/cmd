//! The read-and-run loop of a session.

use super::reader::{self, Input};
use super::session::Session;
use super::{execute, prompt, Context};
use crate::command_line::{parse, Node, ParseError};
use crate::expansion::{expand, Source};
use crate::platform;
use std::io::{self, Read};

/// Asks for the rest of an unfinished command.
const CONTINUATION_PROMPT: &[u8] = b"More? ";

pub fn run(context: &Context) -> io::Result<i32> {
    // Only at a prompt must Ctrl+C leave the session running.
    let _signals = context.interactive.then(platform::SessionSignals::install).transpose()?;
    let mut session = Session::new(context)?;
    let mut input = platform::standard_input();
    match read_and_run(&mut session, &mut input, context.interactive) {
        // Nobody is left to read the output.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(1),
        Err(error) => Err(error),
        Ok(()) => Ok(session.exit_status()),
    }
}

fn read_and_run(session: &mut Session, input: &mut impl Read, interactive: bool) -> io::Result<()> {
    while !session.has_ended() {
        let show_prompt = interactive && session.echo;
        if show_prompt {
            session.print(&prompt::render(session))?;
        }
        match reader::read_line(input)? {
            Input::Line(line) => {
                if run_command(session, input, line, interactive)? && show_prompt {
                    session.print(b"\n")?;
                }
            }
            Input::Interrupted => session.print(b"\n")?,
            Input::End => {
                if interactive {
                    session.print(b"\n")?;
                }
                break;
            }
        }
    }
    Ok(())
}

/// Runs the command that starts on `line`. Returns whether there was one.
fn run_command(
    session: &mut Session,
    input: &mut impl Read,
    line: Vec<u8>,
    interactive: bool,
) -> io::Result<bool> {
    let Some(node) = complete_command(session, input, line, interactive)? else {
        return Ok(false);
    };
    execute::run(session, &node)?;
    Ok(true)
}

/// Parses `line`, reading further lines for as long as it is unfinished.
fn complete_command(
    session: &mut Session,
    input: &mut impl Read,
    line: Vec<u8>,
    interactive: bool,
) -> io::Result<Option<Node>> {
    let mut block = Vec::new();
    let mut next = line;
    loop {
        match expand(&next, &session.variables, Source::CommandLine) {
            Ok(expanded) => block.extend_from_slice(&expanded),
            // Modifiers are only expanded in batch files.
            Err(_) => unreachable!("a command line has no parameter modifiers"),
        }
        let error = match parse(&block) {
            Ok(node) => return Ok(node),
            Err(ParseError::Incomplete) => {
                if interactive {
                    session.print(CONTINUATION_PROMPT)?;
                }
                match reader::read_line(input)? {
                    Input::Line(line) => {
                        block.push(b'\n');
                        next = line;
                        continue;
                    }
                    Input::Interrupted => return Ok(None),
                    Input::End => ParseError::Incomplete,
                }
            }
            Err(error) => error,
        };
        session.fail(&error.to_string());
        return Ok(None);
    }
}
