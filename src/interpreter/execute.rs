//! Walking the parsed command tree.

use super::session::Session;
use super::{builtins, external, help, pipeline, r#for, r#if, redirection};
use crate::command_line::{Command, Node, Redirection};
use crate::expansion::expand_delayed;
use crate::platform;
use std::io;

/// Runs a whole line.
pub fn run(session: &mut Session, node: &Node) -> io::Result<()> {
    let _terminal = platform::TerminalGuard::capture();
    run_node(session, node)
}

pub fn run_node(session: &mut Session, node: &Node) -> io::Result<()> {
    match node {
        Node::Command(command) => redirected(session, &command.redirections, |session| {
            run_command(session, command)
        }),
        Node::Help(command) => help::show(session, command),
        Node::If {
            condition,
            negate,
            when_true,
            when_false,
        } => r#if::run(
            session,
            condition,
            *negate,
            when_true,
            when_false.as_deref(),
        ),
        Node::For {
            variable,
            items,
            body,
        } => r#for::run(session, *variable, items, body),
        Node::Group { body, redirections } => {
            redirected(session, redirections, |session| run_node(session, body))
        }
        Node::Sequence(parts) => run_while(session, parts, |_| true),
        Node::And(parts) => run_while(session, parts, |succeeded| succeeded),
        Node::Or(parts) => run_or(session, parts),
        Node::Pipe(parts) => pipeline::run(session, parts),
    }
}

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

fn run_while(session: &mut Session, parts: &[Node], proceed: fn(bool) -> bool) -> io::Result<()> {
    for (index, part) in parts.iter().enumerate() {
        if session.has_ended() || index > 0 && !proceed(session.command_succeeded()) {
            break;
        }
        run_node(session, part)?;
    }
    Ok(())
}

fn run_or(session: &mut Session, parts: &[Node]) -> io::Result<()> {
    for (index, part) in parts.iter().enumerate() {
        if session.has_ended() || index > 0 && session.command_succeeded() {
            break;
        }
        if index > 0 {
            session.set_status(1);
        }
        run_node(session, part)?;
    }
    Ok(())
}

fn run_command(session: &mut Session, command: &Command) -> io::Result<()> {
    session.set_command_succeeded(true);
    let expanded;
    let text = if session.delayed_expansion {
        expanded = expand_delayed(&command.text, &session.variables);
        &expanded
    } else {
        &command.text
    };
    run_text(session, text)
}

pub fn run_text(session: &mut Session, text: &[u8]) -> io::Result<()> {
    if !builtins::run(session, text)? {
        external::run(session, text);
    }
    Ok(())
}
