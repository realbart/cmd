//! Evaluating `IF` conditions and running the selected block.

use super::execute::run_node;
use super::paths;
use super::session::Session;
use crate::command_line::{Comparison, IfCondition, Node};
use crate::text::fold;
use std::fs;
use std::io;

pub fn run(
    session: &mut Session,
    condition: &IfCondition,
    negate: bool,
    when_true: &Node,
    when_false: Option<&Node>,
) -> io::Result<()> {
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
        IfCondition::Defined(name) => session.variables.get(name).is_some(),
        IfCondition::CmdExtVersion(version) => super::COMMAND_EXTENSION_VERSION >= *version,
        IfCondition::Compare {
            left,
            right,
            operator,
        } => compare(left, right, *operator),
    };
    if condition_matches != negate {
        run_node(session, when_true)
    } else if let Some(when_false) = when_false {
        run_node(session, when_false)
    } else {
        Ok(())
    }
}

fn compare(left: &[u8], right: &[u8], operator: Comparison) -> bool {
    if let (Some(left), Some(right)) = (integer(left), integer(right)) {
        return match operator {
            Comparison::Equal => left == right,
            Comparison::NotEqual => left != right,
            Comparison::Less => left < right,
            Comparison::LessOrEqual => left <= right,
            Comparison::Greater => left > right,
            Comparison::GreaterOrEqual => left >= right,
        };
    }
    match operator {
        Comparison::Equal => left == right,
        Comparison::NotEqual => left != right,
        Comparison::Less => left < right,
        Comparison::LessOrEqual => left <= right,
        Comparison::Greater => left > right,
        Comparison::GreaterOrEqual => left >= right,
    }
}

fn integer(value: &[u8]) -> Option<i128> {
    if value.first() == Some(&b'"') || value.last() == Some(&b'"') {
        return None;
    }
    let text = std::str::from_utf8(value).ok()?;
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        i128::from_str_radix(hex, 16).ok()
    } else {
        text.parse().ok()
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
