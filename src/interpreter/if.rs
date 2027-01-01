//! Evaluating `IF` conditions and running the selected block.

use super::execute::run_node;
use super::paths;
use super::r#for::wildcard_matches;
use super::session::Session;
use crate::command_line::{Comparison, IfCondition, Node};
use crate::text::fold;
use std::fs;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"IF [NOT] EXIST name (command)\n\
IF [NOT] ERRORLEVEL number (command)\n\
IF [NOT] DEFINED name (command)\n\
IF [NOT] CMDEXTVERSION number (command)\n\
IF [/I] [NOT] text1==text2 (command)\n\
IF [NOT] number EQU|NEQ|LSS|LEQ|GTR|GEQ number (command)\n\
\n\
Runs the parenthesised command only when the condition is true.\n\
\n\
  NOT                 Invert the tested condition.\n\
  EXIST name          Test an ordinary mapped path for existence.\n\
  ERRORLEVEL number   True when the current error level is at least number.\n\
  DEFINED name        Test whether an environment variable exists.\n\
  CMDEXTVERSION n     Compare against the extension version, currently 2.\n\
  /I                  Compare text equality without regard to case.\n\
  EQU NEQ             Numeric-equal and numeric-not-equal.\n\
  LSS LEQ GTR GEQ     Numeric ordering; otherwise byte-string ordering.\n\
  (command)           Required parenthesised true/false command blocks.\n\
  ELSE                Select the second parenthesised command when false.\n\
\n\
Comparison operators use numeric values when both operands parse; quoted or\n\
other operands compare as strings.\n\
\n\
Unsupported behavior includes device-specific EXIST rules,\n\
extension toggling, token modifiers,\n\
and unmeasured overflow behavior.\n";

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
    if path.contains(['*', '?']) {
        let slash = path.rfind(['\\', '/']);
        let (directory, pattern) = slash.map_or((".", path.as_str()), |index| {
            (&path[..index], &path[index + 1..])
        });
        return session.entries(directory).is_ok_and(|entries| {
            entries
                .iter()
                .any(|entry| wildcard_matches(pattern, &entry.name))
        });
    }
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
