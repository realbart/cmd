//! Reads a `config.ini` of `bat`.

use crate::platform;
use std::io::{self, Read};
use std::path::Path;

pub const SYSTEM_FILE: &str = "/etc/bat/config.ini";
/// Relative to the home directory.
pub const USER_FILE: &str = ".bat/config.ini";

const MOUNTS: &str = "mounts";
/// Sections that are specified but that `bat` cannot honour yet. Skipping them
/// would, for example, show what the user wants excluded.
const LATER_SECTIONS: [&str; 3] = ["exclude", "startup", "environment"];

/// Who must have written a file for it to be believed.
#[derive(Clone, Copy)]
pub enum Owner {
    Administrator,
    User,
}

/// A `key=value` line of the `[mounts]` section.
pub struct Entry {
    pub key: String,
    pub value: String,
    pub line: usize,
}

/// The mounts written in a file; none if there is no such file.
pub fn read_mounts(file: &Path, owner: Owner) -> Result<Vec<Entry>, String> {
    let text = read_protected(file, owner)
        .map_err(|reason| format!("{}: {reason}", file.display()))?;
    parse(&text).map_err(|(line, reason)| format!("{}:{line}: {reason}", file.display()))
}

fn read_protected(file: &Path, owner: Owner) -> Result<String, String> {
    let mut opened = match platform::open_config(file) {
        Ok(opened) => opened,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(error.to_string()),
    };
    let metadata = opened.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("configuration must be a regular file".into());
    }
    match owner {
        Owner::User if !platform::is_protected(&metadata) => {
            return Err("unsafe settings: the file is writable by others or belongs to \
                        another user"
                .into());
        }
        Owner::Administrator if !platform::is_administrators(&metadata) => {
            return Err("only the administrator may own or write this file".into());
        }
        _ => {}
    }
    let mut text = String::new();
    opened.read_to_string(&mut text).map_err(|error| error.to_string())?;
    Ok(text)
}

fn parse(text: &str) -> Result<Vec<Entry>, (usize, String)> {
    let mut entries = Vec::new();
    let mut in_section = false;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (number, content) in text.lines().map(str::trim).enumerate() {
        let line = number + 1;
        if content.is_empty() || content.starts_with([';', '#']) {
            continue;
        }
        if let Some(header) = content.strip_prefix('[') {
            let name = header
                .strip_suffix(']')
                .ok_or((line, "a section is written as [name]".to_owned()))?
                .trim()
                .to_ascii_lowercase();
            check_section(&name).map_err(|reason| (line, reason))?;
            in_section = true;
        } else if !in_section {
            return Err((line, "a setting must be in a section".into()));
        } else {
            let (key, value) =
                content.split_once('=').ok_or((line, "expected key=value".to_owned()))?;
            entries.push(Entry { key: key.trim().into(), value: value.trim().into(), line });
        }
    }
    Ok(entries)
}

fn check_section(name: &str) -> Result<(), String> {
    if name == MOUNTS {
        return Ok(());
    }
    // `[environment.windows]` and the like belong to `[environment]`.
    let base = name.split('.').next().unwrap_or(name);
    if LATER_SECTIONS.contains(&base) {
        return Err(format!("section [{name}] is not supported yet"));
    }
    Err(format!("unknown section [{name}]"))
}
