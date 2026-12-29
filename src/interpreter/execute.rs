//! Walking the parsed command tree.

use super::session::Session;
use super::{builtins, external};
use crate::command_line::{Command, Node};
use std::io;

const UNSUPPORTED: &str = "Pipes and redirections are not supported yet.";

/// Runs a whole line, or nothing of it when a part cannot be run.
pub fn run(session: &mut Session, node: &Node) -> io::Result<()> {
    if !is_supported(node) {
        session.fail(UNSUPPORTED);
        return Ok(());
    }
    run_node(session, node)
}

fn is_supported(node: &Node) -> bool {
    match node {
        Node::Command(command) => command.redirections.is_empty(),
        Node::Group { body, redirections } => redirections.is_empty() && is_supported(body),
        Node::Pipe(_) => false,
        Node::And(parts) | Node::Or(parts) | Node::Sequence(parts) => {
            parts.iter().all(is_supported)
        }
    }
}

fn run_node(session: &mut Session, node: &Node) -> io::Result<()> {
    match node {
        Node::Command(command) => run_command(session, command),
        Node::Group { body, .. } => run_node(session, body),
        Node::Sequence(parts) => run_while(session, parts, |_| true),
        Node::And(parts) => run_while(session, parts, |status| status == 0),
        Node::Or(parts) => run_while(session, parts, |status| status != 0),
        Node::Pipe(_) => unreachable!("refused before running"),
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
