//! Translating environment values between the session and native programs.

use super::PATH_VARIABLE;
use crate::drives::{Drives, PathError};
use crate::mappings::MountTable;
use crate::platform;
use crate::search_path::SEPARATOR;
use crate::text::fold;
use crate::variables::Variables;
use crate::virtual_path::split_drive;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::Path;

/// Imports session values without changing what unchanged native children inherit.
pub(super) fn import_environment(mounts: &MountTable) -> Variables {
    let mut variables = Variables::default();
    for (name, value) in env::vars_os() {
        let name = platform::into_bytes(name);
        let shown = if fold(&name) == fold(PATH_VARIABLE.as_bytes()) {
            value
        } else {
            import_value(&value, mounts)
        };
        variables.import(&name, &platform::into_bytes(shown));
    }
    variables
}

fn import_value(value: &OsStr, mounts: &MountTable) -> OsString {
    let Some(native) = value.to_str() else {
        return value.to_os_string();
    };
    let mut shown = Vec::new();
    for path in env::split_paths(native) {
        if !path.is_absolute() {
            return value.to_os_string();
        }
        let Some(path) = path.to_str() else {
            return value.to_os_string();
        };
        let entry = import_path(path, mounts).unwrap_or_else(|| path.to_owned());
        if entry.contains(SEPARATOR) {
            return value.to_os_string();
        }
        shown.push(entry);
    }
    OsString::from(shown.join(&SEPARATOR.to_string()))
}

fn import_path(native: &str, mounts: &MountTable) -> Option<String> {
    // Resolving dot components can change directory requirements or follow a symlink.
    if native
        .split('/')
        .any(|component| matches!(component, "." | ".."))
    {
        return None;
    }
    let mut shown = mounts.windows_path(Path::new(native))?;
    if native.ends_with('/') && !shown.ends_with('\\') {
        shown.push('\\');
    }
    Some(shown)
}

/// Translates session paths without changing values that cannot be represented.
pub(super) fn native_value(value: &[u8], drives: &Drives) -> Result<OsString, &'static str> {
    let unchanged = || platform::to_os(value);
    let Ok(shown) = std::str::from_utf8(value) else {
        return Ok(unchanged());
    };
    if !shown.contains(SEPARATOR) {
        return native_path(shown, drives);
    }
    Ok(native_list(shown, drives)?.unwrap_or_else(unchanged))
}

fn native_list(shown: &str, drives: &Drives) -> Result<Option<OsString>, &'static str> {
    let entries: Vec<_> = shown.split(SEPARATOR).collect();
    if !entries.iter().all(|entry| is_absolute_path(entry)) {
        return Ok(None);
    }
    let mut native = Vec::with_capacity(entries.len());
    let mut error = None;
    // A later unrepresentable entry makes lookup errors irrelevant: nothing is translated.
    for entry in entries {
        match native_path(entry, drives) {
            Ok(path) if env::join_paths([&path]).is_ok() => native.push(path),
            // A component containing the native separator makes the whole list ambiguous.
            Ok(_) => return Ok(None),
            Err(reason) => {
                error.get_or_insert(reason);
            }
        }
    }
    if let Some(reason) = error {
        return Err(reason);
    }
    Ok(env::join_paths(native).ok())
}

fn is_absolute_path(path: &str) -> bool {
    let (drive, rest) = split_drive(path);
    path.starts_with('/') || (drive.is_some() && rest.starts_with(['\\', '/']))
}

fn native_path(shown: &str, drives: &Drives) -> Result<OsString, &'static str> {
    let unchanged = || OsString::from(shown);
    let (drive, rest) = split_drive(shown);
    if drive.is_none()
        || !rest.starts_with(['\\', '/'])
        || rest
            .split(['\\', '/'])
            .any(|component| matches!(component, "." | ".."))
    {
        return Ok(unchanged());
    }
    let mut native = match drives.native(shown) {
        Ok(native) => native,
        Err(PathError::NoSuchDrive | PathError::NoSuchPath) => return Ok(unchanged()),
        Err(PathError::Ambiguous(_)) => return Err("Environment path is ambiguous."),
        Err(PathError::NotADirectory) => {
            return Err("An environment path contains a non-directory.")
        }
        Err(PathError::Io(error)) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err("Access denied while resolving an environment path.");
        }
        Err(PathError::Io(_)) => return Err("I/O error while resolving an environment path."),
    };
    if shown.ends_with(['\\', '/']) {
        native.push("");
    }
    Ok(native.into_os_string())
}
