//! Walking the parsed command tree.

use super::session::Session;
use super::{builtins, external, paths, pipeline, redirection};
use crate::command_line::{Command, IfCondition, Node, Redirection};
use crate::expansion::expand_delayed;
use crate::platform;
use crate::text::fold;
use std::fs;
use std::io;

/// Runs a whole line.
pub fn run(session: &mut Session, node: &Node) -> io::Result<()> {
    // Keep the controlling terminal independent of command input redirections.
    let _terminal = platform::TerminalGuard::capture();
    run_node(session, node)
}

pub fn run_node(session: &mut Session, node: &Node) -> io::Result<()> {
    match node {
        Node::Command(command) => redirected(session, &command.redirections, |session| {
            run_command(session, command)
        }),
        Node::If {
            condition,
            negate,
            when_true,
            when_false,
        } => {
            session.set_command_succeeded(true);
            let condition_matches = match condition {
                IfCondition::Equal {
                    left,
                    right,
                    ignore_case,
                } => {
                    if *ignore_case {
                        fold(left) == fold(right)
                    } else {
                        left == right
                    }
                }
                IfCondition::ErrorLevel(level) => session.status() >= *level,
                IfCondition::Exists(path) => path_exists(session, path),
            };
            let matches = condition_matches != *negate;
            if matches {
                run_node(session, when_true)
            } else if let Some(when_false) = when_false {
                run_node(session, when_false)
            } else {
                Ok(())
            }
        }

        Node::Group { body, redirections } => {
            redirected(session, redirections, |session| run_node(session, body))
        }
        Node::Sequence(parts) => run_while(session, parts, |_| true),
        Node::And(parts) => run_while(session, parts, |succeeded| succeeded),
        Node::Or(parts) => run_or(session, parts),
        Node::Pipe(parts) => pipeline::run(session, parts),
    }
}

fn path_exists(session: &mut Session, path: &[u8]) -> bool {
    let path = match paths::without_quotes(path) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    };
    let native = match session.drives.native(&path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    };
    match fs::symlink_metadata(native) {
        Ok(_) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => {
            session.fail(&error.to_string());
            false
        }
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

/// Runs an internal command or a program.
pub fn run_text(session: &mut Session, text: &[u8]) -> io::Result<()> {
    if !builtins::run(session, text)? {
        external::run(session, text);
    }
    Ok(())
}
