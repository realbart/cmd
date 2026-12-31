//! The structure of a command line: commands, operators, groups and redirections.
//!
//! Works on bytes, so names that are not UTF-8 survive. Variables must have been
//! expanded before; splitting a command into its name and arguments comes after.

mod cursor;
mod structure;
mod words;

use std::fmt;

/// Removes batch echo-suppression prefixes from a command.
pub fn without_echo_suppression(mut text: &[u8]) -> &[u8] {
    while let [b'@' | b' ' | b'\t', rest @ ..] = text {
        text = rest;
    }
    text
}

/// One parsed command line.
#[derive(Debug)]
pub enum Node {
    Command(Command),
    /// A condition and its parenthesised true and optional false blocks.
    If {
        condition: IfCondition,
        negate: bool,
        when_true: Box<Node>,
        when_false: Option<Box<Node>>,
    },
    /// A command block between parentheses.
    Group {
        body: Box<Node>,
        redirections: Vec<Redirection>,
    },
    /// Two or more parts joined by `|`.
    Pipe(Vec<Node>),
    /// Two or more parts joined by `&&`.
    And(Vec<Node>),
    /// Two or more parts joined by `||`.
    Or(Vec<Node>),
    /// Two or more parts joined by `&` or a newline.
    Sequence(Vec<Node>),
}

#[derive(Debug)]
pub enum IfCondition {
    Equal {
        left: Vec<u8>,
        right: Vec<u8>,
        ignore_case: bool,
    },
    ErrorLevel(i32),
    Exists(Vec<u8>),
}

#[derive(Debug)]
pub struct Command {
    /// The command and its arguments, with escaping carets and redirections removed.
    pub text: Vec<u8>,
    /// Input syntax before caret removal, without redirections or carriage returns.
    pub raw_text: Vec<u8>,
    /// In the order in which they were written, which is the order to apply them in.
    pub redirections: Vec<Redirection>,
}

#[derive(Debug)]
pub struct Redirection {
    pub handle: u8,
    pub kind: RedirectionKind,
    pub target: Target,
}

#[derive(Debug)]
pub enum RedirectionKind {
    Input,
    Output,
    Append,
}

#[derive(Debug)]
pub enum Target {
    /// A file name as written, quotes included.
    File(Vec<u8>),
    Handle(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// An open group or a trailing caret: more input can complete the line.
    Incomplete,
    Unexpected(&'static str),
    /// An operator without a command after it.
    MissingCommand,
    /// A redirection without a file name or handle.
    MissingTarget,
    TooDeeplyNested,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Incomplete => formatter.write_str("The command is not complete."),
            Self::Unexpected(found) => write!(formatter, "{found} was unexpected at this time."),
            Self::MissingCommand | Self::MissingTarget => {
                formatter.write_str("The syntax of the command is incorrect.")
            }
            Self::TooDeeplyNested => formatter.write_str("The command is nested too deeply."),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a line, or several lines for a block. `None` means there is no command.
pub fn parse(line: &[u8]) -> Result<Option<Node>, ParseError> {
    // cmd.exe drops carriage returns wherever they are.
    let line: Vec<u8> = line.iter().copied().filter(|&byte| byte != b'\r').collect();
    structure::Parser::new(&line).line()
}
