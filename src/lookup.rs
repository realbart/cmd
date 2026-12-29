//! Finding Windows names on a filesystem that may be case-sensitive.

use crate::text::fold;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A name is ambiguous or could not be looked up reliably.
#[derive(Debug)]
pub enum LookupError {
    Ambiguous(String),
    Io(io::Error),
}

/// The native path of `names` below `directory`. An exact name wins, otherwise
/// the only one that differs in case. A name that is not there stays as written,
/// so that it can be created. Also returns the names as they are on disk.
pub fn find(directory: &Path, names: &[String]) -> Result<(PathBuf, Vec<String>), LookupError> {
    let mut path = directory.to_path_buf();
    let mut found = Vec::new();
    for name in names {
        let actual = actual_name(&path, name)?;
        path.push(&actual);
        found.push(actual);
    }
    Ok((path, found))
}

fn actual_name(directory: &Path, name: &str) -> Result<String, LookupError> {
    match directory.join(name).symlink_metadata() {
        Ok(_) => return Ok(name.to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(LookupError::Io(error)),
    }
    let wanted = fold(name.as_bytes());
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(name.to_owned()),
        Err(error) => return Err(LookupError::Io(error)),
    };
    let mut found = None;
    for entry in entries {
        let entry = entry.map_err(LookupError::Io)?;
        let Ok(other) = entry.file_name().into_string() else {
            continue;
        };
        if fold(other.as_bytes()) == wanted {
            if found.is_some() {
                return Err(LookupError::Ambiguous(name.to_owned()));
            }
            found = Some(other);
        }
    }
    Ok(found.unwrap_or_else(|| name.to_owned()))
}
