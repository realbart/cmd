//! The state of one command session.

use super::environment::{import_environment, native_value};
use super::{Context, PATH_VARIABLE};
use crate::drives::Drives;
use crate::drives::PathError;
use crate::mappings::MountTable;
use crate::platform;
use crate::search_path;
use crate::shared_state::StateStore;
use crate::text::fold;
use crate::variables::Variables;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

const HOME_VARIABLE: &str = "HOME";
const CURRENT_DIRECTORY_VARIABLE: &[u8] = b"CD";
const ERROR_LEVEL_VARIABLE: &[u8] = b"ERRORLEVEL";
type DoskeyMacros = RefCell<BTreeMap<(Vec<u8>, Vec<u8>), (Vec<u8>, Vec<u8>)>>;

/// `HOME` when that is an absolute path, as Linux programs expect, and otherwise
/// that of the account.
fn home_directory() -> Option<PathBuf> {
    env::var_os(HOME_VARIABLE)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(platform::home_directory)
}

pub struct Session {
    home: Option<PathBuf>,
    dos_directory: PathBuf,
    pub variables: Variables,
    /// Folded names of the variables that differ from the inherited environment.
    pub(super) changed: BTreeSet<Vec<u8>>,
    initial_native_path: Option<OsString>,
    pub drives: Drives,
    /// The error level of the last command.
    status: i32,
    /// Whether the last command succeeded, independently of its error level.
    command_succeeded: bool,
    /// Whether the prompt is shown (`ECHO ON`).
    pub echo: bool,
    /// Whether `!name!` is expanded when a command runs.
    pub delayed_expansion: bool,
    /// The open `SETLOCAL` scopes, the innermost last.
    pub(super) scopes: Vec<super::scope::Scope>,
    /// The parameters of each running batch file, the innermost last.
    pub(super) arguments: Vec<crate::expansion::Arguments>,
    /// The text of each running batch file, the innermost last, for `CALL :label`.
    pub(super) batch_sources: Vec<Vec<u8>>,
    /// How many batch files run inside each other.
    pub batch_depth: usize,
    /// Set by `GOTO`: the label to move to, which stops the rest of the line.
    jump: Option<Vec<u8>>,
    /// Set by `EXIT /B`: the batch file that runs has to stop.
    leaving_batch: bool,
    /// Set once the session has to end.
    exit: Option<i32>,
    /// Raw host-split arguments of the currently executing external module.
    module_arguments: Vec<Vec<u8>>,
    doskey_lines: RefCell<Vec<Vec<u8>>>,
    doskey_history_limit: Cell<usize>,
    doskey_macros: DoskeyMacros,
    doskey_macro_scope: Vec<u8>,
    doskey_insert_mode: bool,
    attribute_state: Option<StateStore>,
    attribute_state_error: Option<String>,
}

impl Session {
    /// Starts with the inherited environment, the DOS directory in `PATH` and
    /// the drive that shows the current directory.
    pub fn new(context: &Context) -> io::Result<Self> {
        let variables = import_environment(&context.mounts);
        let home = home_directory();
        // A removed directory is as good as one that no drive shows.
        let start = env::current_dir().ok();
        let (drives, warning) =
            Drives::new(context.mounts.clone(), start.as_deref(), home.as_deref())
                .map_err(io::Error::other)?;
        let native_path = env::var_os(PATH_VARIABLE);
        let imported_path = search_path::import(
            native_path.as_deref(),
            &context.mounts,
            &context.dos_directory,
        )?;
        let (attribute_state, attribute_state_error) = match home.as_ref() {
            Some(home) => match StateStore::open_current(home) {
                Ok(store) => (Some(store), None),
                Err(error) => (None, Some(error)),
            },
            None => (None, Some("no usable home directory".to_owned())),
        };
        let mut session = Self {
            home: home.clone(),
            dos_directory: context.dos_directory.clone(),
            variables,
            changed: BTreeSet::new(),
            initial_native_path: imported_path.native,
            drives,
            status: 0,
            command_succeeded: true,
            echo: !context.settings.quiet,
            delayed_expansion: context.settings.delayed_expansion,
            scopes: Vec::new(),
            arguments: Vec::new(),
            batch_sources: Vec::new(),
            batch_depth: 0,
            jump: None,
            leaving_batch: false,
            exit: None,
            module_arguments: Vec::new(),
            doskey_lines: RefCell::new(Vec::new()),
            doskey_history_limit: Cell::new(1000),
            doskey_macros: RefCell::new(BTreeMap::new()),
            doskey_macro_scope: b"BAT".to_vec(),
            doskey_insert_mode: false,
            attribute_state,
            attribute_state_error,
        };
        if let Some(warning) = warning {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(io::stderr(), "{warning}");
        }
        if !imported_path.omitted.is_empty() {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(
                io::stderr(),
                "{} PATH entries cannot be represented and will not be searched by bat.",
                imported_path.omitted.len()
            );
        }
        if imported_path.native_dos_omitted {
            // There is no other place to report that standard error is closed.
            let _ = writeln!(
                io::stderr(),
                "DOS directory cannot be represented in native PATH."
            );
        }
        session
            .variables
            .set(PATH_VARIABLE.as_bytes(), imported_path.windows.as_bytes());
        session.set_home_variables(&context.mounts, home);
        session.update_current_directory();
        session.set_status(0);
        Ok(session)
    }

    /// Lets `%CD%` follow the current drive and directory.
    pub fn update_current_directory(&mut self) {
        let directory = self.drives.current().to_string();
        self.variables
            .set_dynamic(CURRENT_DIRECTORY_VARIABLE, directory.into_bytes());
    }

    /// Tells where the home directory of the user is, as Windows does. Without a
    /// mount that shows it, the variables are removed.
    fn set_home_variables(&mut self, mounts: &MountTable, home: Option<PathBuf>) {
        let shown = home
            .and_then(|home| mounts.windows_path(&home))
            .unwrap_or_default();
        // A Windows path starts with its drive: a letter and a colon.
        let (drive, path) = shown.split_at(shown.len().min(2));
        self.set_variable(b"HOMEDRIVE", drive.as_bytes());
        self.set_variable(b"HOMEPATH", path.as_bytes());
        self.set_variable(b"USERPROFILE", shown.as_bytes());
    }

    pub fn set_variable(&mut self, name: &[u8], value: &[u8]) {
        self.variables.set(name, value);
        self.changed.insert(fold(name));
    }

    /// Gives a program the environment of the session. Variables that were not
    /// changed keep their inherited names, even those that differ only in case.
    pub fn apply_environment(&self, command: &mut Command) -> Result<(), &'static str> {
        for (name, _) in env::vars_os() {
            if self
                .changed
                .contains(&fold(&platform::into_bytes(name.clone())))
            {
                command.env_remove(name);
            }
        }
        let path_key = fold(PATH_VARIABLE.as_bytes());
        for key in &self.changed {
            if *key == path_key {
                continue;
            }
            if let Some((name, value)) = self.variables.entry(key) {
                command.env(platform::to_os(name), native_value(value, &self.drives)?);
            }
        }
        self.apply_search_path(command)
    }

    /// Supplies the startup PATH or translates a later session PATH change.
    fn apply_search_path(&self, command: &mut Command) -> Result<(), &'static str> {
        if !self.changed.contains(&fold(PATH_VARIABLE.as_bytes())) {
            if let Some(path) = &self.initial_native_path {
                command.env(PATH_VARIABLE, path);
            } else {
                command.env_remove(PATH_VARIABLE);
            }
            return Ok(());
        }
        if let Some((name, _)) = self.variables.entry(PATH_VARIABLE.as_bytes()) {
            command.env_remove(platform::to_os(name));
        }
        let current = self
            .variables
            .get(PATH_VARIABLE.as_bytes())
            .unwrap_or_default();
        if current.is_empty() {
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

    pub fn status(&self) -> i32 {
        self.status
    }

    pub fn set_status(&mut self, status: i32) {
        self.status = status;
        self.variables
            .set_dynamic(ERROR_LEVEL_VARIABLE, status.to_string().into_bytes());
    }

    pub fn command_succeeded(&self) -> bool {
        self.command_succeeded
    }

    pub(crate) fn is_dos_command_file(&self, path: &std::path::Path) -> bool {
        path.parent() == Some(self.dos_directory.as_path())
    }

    pub fn set_command_succeeded(&mut self, succeeded: bool) {
        self.command_succeeded = succeeded;
    }

    pub fn has_ended(&self) -> bool {
        self.exit.is_some() || self.leaving_batch || self.jump.is_some()
    }

    pub fn request_jump(&mut self, label: &[u8]) {
        self.jump = Some(label.to_vec());
    }

    /// The label that `GOTO` asked for, once the line that did has stopped.
    pub fn take_jump(&mut self) -> Option<Vec<u8>> {
        self.jump.take()
    }

    /// Stops the running batch file, keeping the error level.
    pub fn leave_batch(&mut self) {
        self.leaving_batch = true;
    }

    /// Ends the scope of `EXIT /B` once its batch file is left.
    pub fn finish_batch(&mut self) {
        self.leaving_batch = false;
    }

    pub fn exit_status(&self) -> i32 {
        self.exit.unwrap_or(self.status())
    }

    pub(crate) fn set_module_arguments(&mut self, arguments: &[Vec<u8>]) {
        self.module_arguments = arguments.to_vec();
    }

    pub(crate) fn clear_module_arguments(&mut self) {
        self.module_arguments.clear();
    }

    pub(crate) fn module_arguments(&self) -> &[Vec<u8>] {
        &self.module_arguments
    }

    pub(crate) fn persistent_state(&self, namespace: &str) -> Result<StateStore, String> {
        let home = self
            .home
            .as_deref()
            .ok_or_else(|| "no usable home directory is available".to_owned())?;
        StateStore::open_persistent_current(home, namespace)
    }

    pub(crate) fn clear_doskey_history(&self) {
        self.doskey_lines.borrow_mut().clear();
    }

    pub(crate) fn set_doskey_lines(&self, lines: Vec<Vec<u8>>) {
        *self.doskey_lines.borrow_mut() = lines;
    }

    pub(crate) fn doskey_lines(&self) -> Vec<Vec<u8>> {
        self.doskey_lines.borrow().clone()
    }

    pub(crate) fn doskey_history_limit(&self) -> usize {
        self.doskey_history_limit.get()
    }

    pub(crate) fn set_doskey_history_limit(&self, limit: usize) {
        self.doskey_history_limit.set(limit);
        let mut lines = self.doskey_lines.borrow_mut();
        if lines.len() > limit {
            let remove = lines.len() - limit;
            lines.drain(..remove);
        }
    }

    pub(crate) fn set_doskey_macro(&self, name: &[u8], text: &[u8]) {
        let mut macros = self.doskey_macros.borrow_mut();
        let key = (fold(&self.doskey_macro_scope), fold(name));
        if text.trim_ascii().is_empty() {
            macros.remove(&key);
        } else {
            macros.insert(key, (name.to_vec(), text.to_vec()));
        }
    }

    pub(crate) fn doskey_macros(&self) -> Vec<(Vec<u8>, Vec<u8>)> {
        self.doskey_macros
            .borrow()
            .iter()
            .filter(|((scope, _), _)| scope == &fold(b"BAT"))
            .map(|(_, value)| value.clone())
            .collect()
    }

    pub(crate) fn doskey_macros_for(&self, scope: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
        let scope = fold(scope);
        self.doskey_macros
            .borrow()
            .iter()
            .filter(|((candidate, _), _)| candidate == &scope)
            .map(|(_, value)| value.clone())
            .collect()
    }

    pub(crate) fn doskey_all_macros(&self) -> Vec<(Vec<u8>, Vec<u8>)> {
        self.doskey_macros.borrow().values().cloned().collect()
    }

    pub(crate) fn set_doskey_macro_scope(&mut self, scope: &[u8]) {
        self.doskey_macro_scope = scope.to_vec();
    }

    pub(crate) fn clear_doskey_macros(&self) {
        self.doskey_macros.borrow_mut().clear();
    }

    pub(crate) fn set_doskey_insert_mode(&mut self, insert: bool) {
        self.doskey_insert_mode = insert;
    }

    pub(crate) fn doskey_insert_mode(&self) -> bool {
        self.doskey_insert_mode
    }

    pub(crate) fn entries(&self, path: &str) -> Result<Vec<crate::drives::DirectoryEntry>, String> {
        let mut entries = self.drives.entries(path).map_err(|error| match error {
            PathError::Io(error) if error.kind() == std::io::ErrorKind::NotFound => {
                "The system cannot find the path specified.".to_owned()
            }
            error => error.to_string(),
        })?;
        for entry in &mut entries {
            entry.hidden = crate::attributes::effective_hidden(
                self.attribute_state.as_ref(),
                &entry.path,
                &entry.name,
            )?;
        }
        Ok(entries)
    }

    pub(crate) fn set_hidden_attribute(&self, path: &str, hidden: bool) -> Result<(), String> {
        let store = self.attribute_state.as_ref().ok_or_else(|| {
            format!(
                "attribute state is unavailable: {}",
                self.attribute_state_error
                    .as_deref()
                    .unwrap_or("no state store")
            )
        })?;
        let native = self
            .drives
            .native(path)
            .map_err(|error| error.to_string())?;
        let name = native
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "attribute target has an unsupported name".to_owned())?;
        crate::attributes::set_hidden(store, &native, name, hidden)
    }

    pub(crate) fn refresh_hidden_attribute(
        &self,
        path: &std::path::Path,
        before: &std::fs::Metadata,
    ) -> Result<(), String> {
        let Some(store) = self.attribute_state.as_ref() else {
            return Ok(());
        };
        crate::attributes::refresh(store, path, before)
    }

    pub(crate) fn expand_doskey_macro(&self, line: &[u8]) -> Vec<u8> {
        let end = line
            .iter()
            .position(|byte| byte.is_ascii_whitespace())
            .unwrap_or(line.len());
        let key = (fold(b"BAT"), fold(&line[..end]));
        let macros = self.doskey_macros.borrow();
        let Some((_, text)) = macros.get(&key) else {
            return line.to_vec();
        };
        let arguments = &line[end..];
        Self::expand_macro_text(
            text,
            Self::macro_parameters(arguments),
            arguments.trim_ascii_start(),
        )
    }

    /// Writes to standard output at once, so that it stays in order with the
    /// output of programs.
    pub fn print(&self, bytes: &[u8]) -> io::Result<()> {
        let mut output = io::stdout().lock();
        output.write_all(bytes)?;
        output.flush()
    }

    fn macro_parameters(arguments: &[u8]) -> Vec<Vec<u8>> {
        let mut parameters = Vec::new();
        let mut current = Vec::new();
        let mut quoted = false;
        for &byte in arguments.trim_ascii_start() {
            match byte {
                b'"' => {
                    quoted = !quoted;
                    current.push(byte);
                }
                byte if byte.is_ascii_whitespace() && !quoted => {
                    if !current.is_empty() {
                        parameters.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(byte),
            }
        }
        if !current.is_empty() {
            parameters.push(current);
        }
        parameters
    }

    fn expand_macro_text(text: &[u8], parameters: Vec<Vec<u8>>, all: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        let mut rest = text;
        while let Some(position) = rest.iter().position(|&byte| byte == b'$') {
            output.extend_from_slice(&rest[..position]);
            rest = &rest[position + 1..];
            let Some((&code, after)) = rest.split_first() else {
                output.push(b'$');
                break;
            };
            match code.to_ascii_uppercase() {
                b'1'..=b'9' => {
                    output.extend_from_slice(
                        parameters
                            .get(usize::from(code - b'1'))
                            .map_or(&[], Vec::as_slice),
                    );
                }
                b'*' => output.extend_from_slice(all),
                b'T' => output.push(b'&'),
                b'G' => output.push(b'>'),
                b'L' => output.push(b'<'),
                b'B' => output.push(b'|'),
                b'$' => output.push(b'$'),
                other => {
                    output.push(b'$');
                    output.push(other);
                }
            }
            rest = after;
        }
        output.extend_from_slice(rest);
        output
    }

    /// Reports an error and marks the current command as failed.
    pub fn fail(&mut self, message: &str) {
        // There is no other place to report that standard error is closed.
        let _ = writeln!(io::stderr(), "{message}");
        self.set_status(1);
        self.set_command_succeeded(false);
    }
}
