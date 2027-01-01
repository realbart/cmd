//! Percent expansion: `%name%` everywhere, `%1`, `%*` and `%%` in batch files.
//!
//! It runs once over a line, before the line is parsed, so inserted values are
//! never expanded again. A command line keeps what it cannot expand; a batch
//! file drops it.

mod delayed;
mod parameters;
pub(crate) mod path_modifiers;
mod substitution;

pub use parameters::Arguments;

use crate::variables::Variables;

/// Where the line comes from, which decides the rules.
#[derive(Clone, Copy)]
pub enum Source<'a> {
    CommandLine,
    BatchFile(&'a Arguments),
}

/// `%~` with path modifiers, such as `%~dp0`, needs virtual paths.
#[derive(Debug, PartialEq, Eq)]
pub struct UnsupportedModifier;

pub fn expand(
    line: &[u8],
    variables: &Variables,
    source: Source,
) -> Result<Vec<u8>, UnsupportedModifier> {
    expand_with_drives(line, variables, source, None)
}

pub fn expand_with_drives(
    line: &[u8],
    variables: &Variables,
    source: Source,
    drives: Option<&crate::drives::Drives>,
) -> Result<Vec<u8>, UnsupportedModifier> {
    Expander {
        rest: line,
        output: Vec::with_capacity(line.len()),
        variables,
        source,
        drives,
    }
    .run()
}

/// Expands `!name!` in a command that is about to run.
pub fn expand_delayed(text: &[u8], variables: &Variables) -> Vec<u8> {
    delayed::expand(text, variables)
}

struct Expander<'a> {
    rest: &'a [u8],
    output: Vec<u8>,
    variables: &'a Variables,
    source: Source<'a>,
    drives: Option<&'a crate::drives::Drives>,
}

impl Expander<'_> {
    fn run(mut self) -> Result<Vec<u8>, UnsupportedModifier> {
        while let Some(percent) = self.rest.iter().position(|&byte| byte == b'%') {
            self.output.extend_from_slice(&self.rest[..percent]);
            self.rest = &self.rest[percent + 1..];
            self.after_percent()?;
        }
        self.output.extend_from_slice(self.rest);
        Ok(self.output)
    }

    fn after_percent(&mut self) -> Result<(), UnsupportedModifier> {
        if let Source::BatchFile(arguments) = self.source {
            if let Some(rest) = self.rest.strip_prefix(b"%") {
                self.output.push(b'%');
                self.rest = rest;
                return Ok(());
            }
            if let Some(rest) =
                arguments.expand(self.rest, &mut self.output, self.drives, self.variables)?
            {
                self.rest = rest;
                return Ok(());
            }
        }
        self.variable();
        Ok(())
    }

    /// `%name%` or `%name:...%`.
    fn variable(&mut self) {
        let Some(end) = self
            .rest
            .iter()
            .position(|&byte| byte == b'%' || byte == b':')
        else {
            return self.unmatched_percent();
        };
        let value = self.variables.get(&self.rest[..end]);
        let has_modifier = self.rest[end] == b':';
        let after = &self.rest[end + 1..];
        match value {
            Some(value) if !has_modifier => {
                self.output.extend_from_slice(value);
                self.rest = after;
            }
            Some(value) => match substitution::apply(value, after, b'%') {
                Some((result, rest)) => {
                    self.output.extend_from_slice(&result);
                    self.rest = rest;
                }
                None => self.unmatched_percent(),
            },
            // A batch file drops an unknown `%name%`, or only `%name:`.
            None if matches!(self.source, Source::BatchFile(_)) => self.rest = after,
            None => self.unmatched_percent(),
        }
    }

    fn unmatched_percent(&mut self) {
        if matches!(self.source, Source::CommandLine) {
            self.output.push(b'%');
        }
    }
}
