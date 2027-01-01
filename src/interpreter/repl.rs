//! The read-and-run loop of a session.

use super::reader::{self, Input};
use super::session::Session;
use super::{execute, line_editor, prompt, Context};
use crate::command_line::without_echo_suppression;
use crate::command_line::{parse, Node, ParseError};
use crate::expansion::{expand_with_drives, Source};
use crate::platform;
use std::io::{self, Read};

/// Asks for the rest of an unfinished command.
const CONTINUATION_PROMPT: &[u8] = b"More? ";

pub fn run(context: &Context, command: Option<Vec<u8>>, keep_open: bool) -> io::Result<i32> {
    let mut session = Session::new(context)?;
    let mut input = platform::standard_input();
    let result = (|| {
        if let Some(command) = command {
            let mut command_input = io::Cursor::new(command);
            read_and_run(&mut session, &mut command_input, false)?;
            if !keep_open || session.has_ended() {
                return Ok(());
            }
        }
        // Only at a prompt must Ctrl+C leave the session running.
        let _signals = context
            .interactive
            .then(platform::SessionSignals::install)
            .transpose()?;
        read_and_run(&mut session, &mut input, context.interactive)
    })();
    match result {
        // Nobody is left to read the output.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(1),
        Err(error) => Err(error),
        Ok(()) => Ok(session.exit_status()),
    }
}

pub(super) fn read_and_run(
    session: &mut Session,
    input: &mut impl Read,
    interactive: bool,
) -> io::Result<()> {
    let mut history = if interactive {
        line_editor::History::load(session)
    } else {
        line_editor::History::default()
    };
    while !session.has_ended() {
        let show_prompt = interactive && session.echo;
        if show_prompt {
            session.print(&prompt::render(session))?;
        }
        let next = if interactive {
            line_editor::read_line(session, input, &mut history)?
        } else {
            reader::read_line(input)?
        };
        match next {
            Input::Line(line) => {
                if run_command(session, input, line, interactive, false)? && show_prompt {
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
pub(super) fn run_command(
    session: &mut Session,
    input: &mut impl Read,
    line: Vec<u8>,
    interactive: bool,
    in_batch: bool,
) -> io::Result<bool> {
    let line = if in_batch {
        line
    } else {
        session.expand_doskey_macro(&line)
    };
    let Some((node, text)) = complete_command(session, input, line, interactive, in_batch)? else {
        return Ok(false);
    };
    if in_batch && session.echo && !text.starts_with(b"@") {
        let prompt = prompt::render(session);
        session.print(
            &[
                &b"\n"[..],
                &prompt,
                without_echo_suppression(&text),
                &b" \n"[..],
            ]
            .concat(),
        )?;
    }
    execute::run(session, &node)?;
    Ok(true)
}

/// Parses `line`, reading further lines for as long as it is unfinished.
fn complete_command(
    session: &mut Session,
    input: &mut impl Read,
    line: Vec<u8>,
    interactive: bool,
    in_batch: bool,
) -> io::Result<Option<(Node, Vec<u8>)>> {
    let mut block = Vec::new();
    let mut next = line;
    loop {
        // A copy, since running the line may shift the parameters.
        let arguments = session.arguments.last().filter(|_| in_batch).cloned();
        let source = arguments
            .as_ref()
            .map_or(Source::CommandLine, Source::BatchFile);
        match expand_with_drives(&next, &session.variables, source, Some(&session.drives)) {
            Ok(expanded) => block.extend_from_slice(&expanded),
            Err(_) => {
                session.fail("Parameter modifiers are not supported yet.");
                return Ok(None);
            }
        }
        let error = match parse(&block) {
            Ok(node) => return Ok(node.map(|node| (node, block))),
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
