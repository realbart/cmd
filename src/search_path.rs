//! `PATH` as a session writes it, such as `A:\usr\bin;A:\bin`, and as programs
//! expect it.

use crate::drives::Drives;
use crate::lookup;
use crate::mappings::MountTable;
use crate::virtual_path::{is_name, split_drive};
use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

const SEPARATOR: char = ';';

/// The Windows form of a native `PATH`, in the same order. Also returns the
/// directories that have none: no drive shows them, or their names cannot be
/// written in Windows.
pub fn to_windows(native: &OsStr, mounts: &MountTable) -> (String, Vec<PathBuf>) {
    let mut shown = Vec::new();
    let mut left_out = Vec::new();
    for directory in env::split_paths(native) {
        let written = if directory.is_absolute() {
            mounts.windows_path(&directory)
        } else {
            relative(&directory)
        };
        match written.filter(|written| !written.contains(SEPARATOR)) {
            Some(written) => shown.push(written),
            None => left_out.push(directory),
        }
    }
    (shown.join(";"), left_out)
}

/// An empty entry means the current directory, which is written as `.`.
fn relative(directory: &Path) -> Option<String> {
    let names = directory
        .to_str()?
        .split('/')
        .map(|name| (matches!(name, "" | "." | "..") || is_name(name)).then_some(name))
        .collect::<Option<Vec<_>>>()?;
    let written = names.join("\\");
    Some(if written.is_empty() { ".".to_owned() } else { written })
}

/// The directories of a Windows `PATH`. Quotes group and are removed.
pub fn entries(windows: &str) -> impl Iterator<Item = String> + '_ {
    let mut quoted = false;
    windows
        .split(move |character| {
            quoted ^= character == '"';
            character == SEPARATOR && !quoted
        })
        .map(|entry| entry.replace('"', ""))
        .filter(|entry| !entry.is_empty())
}

/// The native form of a Windows `PATH` that was set in the session. Entries that
/// lead nowhere, such as a drive that does not exist, are left out.
pub fn to_native(windows: &[u8], drives: &Drives) -> (OsString, usize) {
    let Ok(windows) = std::str::from_utf8(windows) else {
        return (OsString::new(), 1);
    };
    let mut directories = Vec::new();
    let mut omitted = 0;
    for entry in entries(windows) {
        let native = drives.native(&entry).ok().and_then(|native| {
            let relative = split_drive(&entry).0.is_none() && !entry.starts_with(['\\', '/']);
            if !relative {
                return Some(native);
            }
            let cwd = env::current_dir().ok()?;
            let names: Vec<String> = entry.split(['\\', '/']).map(str::to_owned).collect();
            let (found, names) = lookup::find(&cwd, &names).ok()?;
            if found == native {
                Some(names.iter().collect())
            } else {
                Some(native)
            }
        });
        match native.filter(|directory| env::join_paths([directory]).is_ok()) {
            Some(directory) => directories.push(directory),
            None => omitted += 1,
        }
    }
    (env::join_paths(directories).expect("every directory can be listed"), omitted)
}
