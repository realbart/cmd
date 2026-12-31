//! `SETLOCAL` and `ENDLOCAL`: changes to the session that end with their scope.

use super::session::Session;
use crate::variables::Variables;
use std::collections::BTreeSet;
use std::io::{self, Write};

/// What `SETLOCAL` keeps for `ENDLOCAL`.
pub struct Scope {
    /// The batch file that started it, which ends it at the latest.
    batch_depth: usize,
    variables: Variables,
    changed: BTreeSet<Vec<u8>>,
    delayed_expansion: bool,
    directory: String,
}

impl Session {
    /// Starts a scope in the running batch file. Outside batch files `SETLOCAL`
    /// has no effect.
    pub fn begin_scope(&mut self) {
        if self.batch_depth == 0 {
            return;
        }
        self.scopes.push(Scope {
            batch_depth: self.batch_depth,
            variables: self.variables.clone(),
            changed: self.changed.clone(),
            delayed_expansion: self.delayed_expansion,
            directory: self.drives.current().to_string(),
        });
    }

    /// Ends the last scope of the running batch file, if it has one.
    pub fn end_scope(&mut self) {
        if self
            .scopes
            .last()
            .is_some_and(|scope| scope.batch_depth == self.batch_depth)
        {
            if let Some(scope) = self.scopes.pop() {
                self.restore(scope);
            }
        }
    }

    /// A batch file ends the scopes that it left open.
    pub fn end_scopes_of_batch(&mut self) {
        while self
            .scopes
            .last()
            .is_some_and(|scope| scope.batch_depth == self.batch_depth)
        {
            self.end_scope();
        }
    }

    fn restore(&mut self, scope: Scope) {
        let status = self.status();
        self.variables = scope.variables;
        self.changed = scope.changed;
        self.delayed_expansion = scope.delayed_expansion;
        if let Err(error) = self.drives.change_directory(&scope.directory, true) {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(io::stderr(), "{}: {error}", scope.directory);
        }
        // Both are kept up to date by `bat`, not part of what was saved.
        self.set_status(status);
        self.update_current_directory();
    }
}
