//! The state of one command session.

use super::{native_search_path, Context, PATH_VARIABLE};
use crate::drives::Drives;
use crate::mappings::MountTable;
use crate::platform;
use crate::search_path;
use crate::text::fold;
use crate::variables::Variables;
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

const HOME_VARIABLE: &str = "HOME";
const CURRENT_DIRECTORY_VARIABLE: &[u8] = b"CD";

/// `HOME` when that is an absolute path, as Linux programs expect, and otherwise
/// that of the account.
fn home_directory() -> Option<PathBuf> {
    env::var_os(HOME_VARIABLE)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(platform::home_directory)
}

pub struct Session {
    pub variables: Variables,
    /// Folded names of the variables that differ from the inherited environment.
    changed: BTreeSet<Vec<u8>>,
    pub drives: Drives,
    /// The original native `PATH`, until the session explicitly changes it.
    inherited_path: Option<OsString>,
    /// The exit status of the last command.
    pub status: i32,
    /// Whether the prompt is shown (`ECHO ON`).
    pub echo: bool,
    /// Set once the session has to end.
    exit: Option<i32>,
}

impl Session {
    /// Starts with the inherited environment, the DOS directory in `PATH` and
    /// the drive that shows the current directory.
    pub fn new(context: &Context) -> io::Result<Self> {
        let mut variables = Variables::default();
        for (name, value) in env::vars_os() {
            variables.import(&platform::into_bytes(name), &platform::into_bytes(value));
        }
        let home = home_directory();
        // A removed directory is as good as one that no drive shows.
        let start = env::current_dir().ok();
        let (drives, warning) =
            Drives::new(context.mounts.clone(), start.as_deref(), home.as_deref())
                .map_err(io::Error::other)?;
        let native_path = native_search_path(context)?;
        let (shown_path, left_out) = search_path::to_windows(&native_path, &context.mounts);
        let mut session = Self {
            variables,
            changed: BTreeSet::new(),
            drives,
            inherited_path: None,
            status: 0,
            echo: true,
            exit: None,
        };
        if let Some(warning) = warning {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(io::stderr(), "{warning}");
        }
        if !left_out.is_empty() {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(
                io::stderr(),
                "{} PATH entries cannot be represented and will not be searched by bat.",
                left_out.len()
            );
        }
        session.set_variable(PATH_VARIABLE.as_bytes(), shown_path.as_bytes());
        session.inherited_path = Some(native_path);
        session.set_home_variables(&context.mounts, home);
        session.update_current_directory();
        Ok(session)
    }

    /// Lets `%CD%` follow the current drive and directory.
    pub fn update_current_directory(&mut self) {
        let directory = self.drives.current().to_string();
        self.variables.set_dynamic(CURRENT_DIRECTORY_VARIABLE, directory.into_bytes());
    }

    /// Tells where the home directory of the user is, as Windows does. Without a
    /// mount that shows it, the variables are removed.
    fn set_home_variables(&mut self, mounts: &MountTable, home: Option<PathBuf>) {
        let shown = home.and_then(|home| mounts.windows_path(&home)).unwrap_or_default();
        // A Windows path starts with its drive: a letter and a colon.
        let (drive, path) = shown.split_at(shown.len().min(2));
        self.set_variable(b"HOMEDRIVE", drive.as_bytes());
        self.set_variable(b"HOMEPATH", path.as_bytes());
        self.set_variable(b"USERPROFILE", shown.as_bytes());
    }

    pub fn set_variable(&mut self, name: &[u8], value: &[u8]) {
        if fold(name) == fold(PATH_VARIABLE.as_bytes()) {
            self.inherited_path = None;
        }
        self.variables.set(name, value);
        self.changed.insert(fold(name));
    }

    /// Gives a program the environment of the session. Variables that were not
    /// changed keep their inherited names, even those that differ only in case.
    pub fn apply_environment(&self, command: &mut Command) -> Result<(), &'static str> {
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
        self.apply_search_path(command)
    }

    /// Programs expect a native `PATH` under exactly that name.
    fn apply_search_path(&self, command: &mut Command) -> Result<(), &'static str> {
        if let Some((name, _)) = self.variables.entry(PATH_VARIABLE.as_bytes()) {
            command.env_remove(platform::to_os(name));
        }
        let current = self.variables.get(PATH_VARIABLE.as_bytes()).unwrap_or_default();
        if let Some(native) = &self.inherited_path {
            // This keeps the directories that no drive shows.
            command.env(PATH_VARIABLE, native);
        } else if current.is_empty() {
            command.env_remove(PATH_VARIABLE);
        } else {
            let (native, omitted) = search_path::to_native(current, &self.drives);
            if native.is_empty() {
                return Err("PATH has no representable entries for the native program.");
            }
            if omitted > 0 {
                // There is no other place to report that standard error is closed.
                let _ = writeln!(
                    io::stderr(),
                    "{omitted} PATH entries cannot be represented for the native program."
                );
            }
            command.env(PATH_VARIABLE, native);
        }
        Ok(())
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
