//! `PATH` as a session writes it, such as `A:\usr\bin;A:\bin`, and as programs
//! expect it.

use crate::drives::Drives;
use crate::lookup;
use crate::mappings::MountTable;
use crate::virtual_path::{is_name, split_drive};
use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) const SEPARATOR: char = ';';

pub struct ImportedPath {
    pub windows: String,
    pub omitted: Vec<PathBuf>,
    pub native: Option<OsString>,
    pub native_dos_omitted: bool,
}

/// Imports PATH and adds the DOS directory once to its session and native forms.
pub fn import(
    native: Option<&OsStr>,
    mounts: &MountTable,
    dos: &Path,
) -> io::Result<ImportedPath> {
    let mut shown = Vec::new();
    let mut left_out = Vec::new();
    let resolved_dos = dos.canonicalize()?;
    let mut dos_shown = false;
    let mut dos_listed = false;
    for directory in native.into_iter().flat_map(env::split_paths) {
        // Relative and inaccessible entries cannot be stable DOS aliases.
        let is_dos = directory.is_absolute()
            && directory.canonicalize().is_ok_and(|resolved| resolved == resolved_dos);
        dos_listed |= is_dos;
        match windows_entry(&directory, mounts) {
            Some(written) => {
                dos_shown |= is_dos;
                shown.push(written);
            }
            None => left_out.push(directory),
        }
    }
    if !dos_shown {
        if let Some(written) = windows_entry(dos, mounts) {
            shown.insert(0, written);
            dos_shown = true;
        } else if !dos_listed {
            left_out.push(dos.to_path_buf());
        }
    }
    let (native, native_dos_omitted) = startup_native_path(native, dos, dos_shown, dos_listed);
    Ok(ImportedPath {
        windows: shown.join(&SEPARATOR.to_string()),
        omitted: left_out,
        native,
        native_dos_omitted,
    })
}

/// Retains inherited native entries and reports when the DOS entry cannot fit.
fn startup_native_path(
    native: Option<&OsStr>,
    dos: &Path,
    dos_shown: bool,
    dos_listed: bool,
) -> (Option<OsString>, bool) {
    if dos_shown && !dos_listed {
        let directories =
            std::iter::once(dos.to_path_buf()).chain(native.into_iter().flat_map(env::split_paths));
        match env::join_paths(directories) {
            Ok(path) => return (Some(path), false),
            Err(_) => return (native.map(OsStr::to_os_string), true),
        }
    }
    (native.map(OsStr::to_os_string), false)
}

fn windows_entry(directory: &Path, mounts: &MountTable) -> Option<String> {
    let written = if directory.is_absolute() {
        mounts.windows_path(directory)
    } else {
        relative(directory)
    };
    written.filter(|written| !written.contains(SEPARATOR))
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
