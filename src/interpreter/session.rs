//! The state of one command session.

use super::{search_path, Context, PATH_VARIABLE};
use crate::platform;
use crate::text::fold;
use crate::variables::Variables;
use std::collections::BTreeSet;
use std::env;
use std::io::{self, Write};
use std::process::Command;

pub struct Session {
    pub variables: Variables,
    /// Folded names of the variables that differ from the inherited environment.
    changed: BTreeSet<Vec<u8>>,
    /// The exit status of the last command.
    pub status: i32,
    /// Whether the prompt is shown (`ECHO ON`).
    pub echo: bool,
    /// Set once the session has to end.
    exit: Option<i32>,
}

impl Session {
    /// Starts with the inherited environment and the DOS directory in `PATH`.
    pub fn new(context: &Context) -> io::Result<Self> {
        let mut variables = Variables::default();
        for (name, value) in env::vars_os() {
            variables.set(&platform::into_bytes(name), &platform::into_bytes(value));
        }
        let mut session =
            Self { variables, changed: BTreeSet::new(), status: 0, echo: true, exit: None };
        let path = platform::into_bytes(search_path(context)?);
        session.set_variable(PATH_VARIABLE.as_bytes(), &path);
        Ok(session)
    }

    pub fn set_variable(&mut self, name: &[u8], value: &[u8]) {
        self.variables.set(name, value);
        self.changed.insert(fold(name));
    }

    /// Gives a program the environment of the session. Variables that were not
    /// changed keep their inherited names, even those that differ only in case.
    pub fn apply_environment(&self, command: &mut Command) {
        for (name, _) in env::vars_os() {
            if self.changed.contains(&fold(&platform::into_bytes(name.clone()))) {
                command.env_remove(name);
            }
        }
        for key in &self.changed {
            if let Some((name, value)) = self.variables.entry(key) {
                command.env(platform::to_os(name), platform::to_os(value));
            }
        }
    }

    pub fn end(&mut self, status: i32) {
        self.exit = Some(status);
    }

    pub fn has_ended(&self) -> bool {
        self.exit.is_some()
    }

    pub fn exit_status(&self) -> i32 {
        self.exit.unwrap_or(self.status)
    }

    /// Writes to standard output at once, so that it stays in order with the
    /// output of programs.
    pub fn print(&self, bytes: &[u8]) -> io::Result<()> {
        let mut output = io::stdout().lock();
        output.write_all(bytes)?;
        output.flush()
    }

    /// Reports an error and marks the current command as failed.
    pub fn fail(&mut self, message: &str) {
        // There is no other place to report that standard error is closed.
        let _ = writeln!(io::stderr(), "{message}");
        self.status = 1;
    }
}
