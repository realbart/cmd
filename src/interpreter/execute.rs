//! Walking the parsed command tree.

use super::session::Session;
use super::{builtins, external, pipeline, redirection};
use crate::command_line::{Command, Node, Redirection};
use crate::platform;
use std::io;

/// Runs a whole line.
pub fn run(session: &mut Session, node: &Node) -> io::Result<()> {
    // Programs in a pipe or with redirected input cannot restore the terminal.
    let _terminal = platform::TerminalGuard::capture();
    run_node(session, node)
}

pub fn run_node(session: &mut Session, node: &Node) -> io::Result<()> {
    match node {
        Node::Command(command) => redirected(session, &command.redirections, |session| {
            run_command(session, command)
        }),
        Node::Group { body, redirections } => {
            redirected(session, redirections, |session| run_node(session, body))
        }
        Node::Sequence(parts) => run_while(session, parts, |_| true),
        Node::And(parts) => run_while(session, parts, |status| status == 0),
        Node::Or(parts) => run_while(session, parts, |status| status != 0),
        Node::Pipe(parts) => pipeline::run(session, parts),
    }
}

/// Runs with the handles redirected, or not at all when that fails.
fn redirected(
    session: &mut Session,
    redirections: &[Redirection],
    run: impl FnOnce(&mut Session) -> io::Result<()>,
) -> io::Result<()> {
    match redirection::apply(&session.drives, redirections) {
        Ok(_handles) => run(session),
        Err(message) => {
            session.fail(&message);
            Ok(())
        }
    }
}

/// Runs the first part, and each next one as long as the status allows it.
fn run_while(session: &mut Session, parts: &[Node], proceed: fn(i32) -> bool) -> io::Result<()> {
    for (index, part) in parts.iter().enumerate() {
        if session.has_ended() || index > 0 && !proceed(session.status) {
            break;
        }
        run_node(session, part)?;
    }
    Ok(())
}

fn run_command(session: &mut Session, command: &Command) -> io::Result<()> {
    if !builtins::run(session, &command.text)? {
        external::run(session, &command.text);
    }
    Ok(())
}
