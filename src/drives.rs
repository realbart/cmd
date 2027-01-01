//! The drives of a session and the current directory on each of them.

use crate::lookup;
use crate::mappings::MountTable;
use crate::text::fold;
use crate::virtual_path::{split_drive, VirtualPath};
use std::collections::BTreeMap;
use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Why a path cannot be used; displays as the message of `cmd.exe`.
#[derive(Debug)]
pub enum PathError {
    NoSuchPath,
    NoSuchDrive,
    NotADirectory,
    Ambiguous(String),
    Io(io::Error),
}

/// One native entry that remains visible in the virtual directory tree.
pub(crate) struct DirectoryEntry {
    pub name: String,
    pub path: PathBuf,
    pub file_type: fs::FileType,
    pub size: u64,
    pub modified: Option<std::time::SystemTime>,
    pub created: Option<std::time::SystemTime>,
    pub accessed: Option<std::time::SystemTime>,
    pub hidden: bool,
}

impl fmt::Display for PathError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoSuchPath => formatter.write_str("The system cannot find the path specified."),
            Self::NoSuchDrive => formatter.write_str("The system cannot find the drive specified."),
            Self::NotADirectory => formatter.write_str("The directory name is invalid."),
            Self::Ambiguous(name) => {
                write!(
                    formatter,
                    "Several names differ only in case from '{name}'."
                )
            }
            Self::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                formatter.write_str("Access is denied.")
            }
            Self::Io(error) => write!(formatter, "{error}"),
        }
    }
}

/// The process works in the directory of the current drive, so that programs
/// start there.
pub struct Drives {
    mounts: MountTable,
    current: char,
    /// The directories of the drives that are not at their root.
    directories: BTreeMap<char, VirtualPath>,
}

impl Drives {
    /// Starts on the drive that shows `start`, the directory of the process. If
    /// none does, moves to `fallback` or else to a mounted directory, and also
    /// returns a warning that says so.
    pub fn new(
        mounts: MountTable,
        start: Option<&Path>,
        fallback: Option<&Path>,
    ) -> Result<(Self, Option<String>), String> {
        let shown = |path: &Path| mounts.windows_path(path);
        let (path, warning) = match start.and_then(shown) {
            Some(path) => (path, None),
            None => {
                let path = fallback
                    .and_then(shown)
                    .or_else(|| mounts.latest_location())
                    .ok_or("no drive shows any directory")?;
                let warning = format!("The current directory is not on any drive; using {path}.");
                (path, Some(warning))
            }
        };
        let mut drives = Self {
            mounts,
            current: 'A',
            directories: BTreeMap::new(),
        };
        drives
            .change_directory(&path, true)
            .map_err(|error| format!("{path}: {error}"))?;
        Ok((drives, warning))
    }

    pub fn current(&self) -> VirtualPath {
        self.directory(self.current)
    }

    fn directory(&self, drive: char) -> VirtualPath {
        let drive = drive.to_ascii_uppercase();
        self.directories
            .get(&drive)
            .cloned()
            .unwrap_or_else(|| VirtualPath::root(drive))
    }

    /// The current directory of the drive that `typed` names.
    pub fn directory_on(&self, drive: char) -> Result<VirtualPath, PathError> {
        if !self.mounts.has_drive(drive) {
            return Err(PathError::NoSuchDrive);
        }
        Ok(self.directory(drive))
    }

    /// The native path for a file or directory as typed.
    pub fn native(&self, typed: &str) -> Result<PathBuf, PathError> {
        self.find(typed).map(|(native, _)| native)
    }

    /// The full Windows path for an existing or createable path as typed.
    pub fn shown(&self, typed: &str) -> Result<String, PathError> {
        self.find(typed).map(|(_, path)| path.to_string())
    }

    /// The Windows path for a native file shown through the mount table.
    pub fn shown_native(&self, native: &std::path::Path) -> Option<String> {
        self.mounts.windows_path(native)
    }

    /// Enumerates native entries visible through the mount/exclusion table.
    pub(crate) fn entries(&self, typed: &str) -> Result<Vec<DirectoryEntry>, PathError> {
        let (native, virtual_directory) = self.find(typed)?;
        let shown_directory = virtual_directory.to_string();
        let entries = fs::read_dir(native).map_err(PathError::Io)?;
        let mut visible = Vec::new();
        for entry in entries {
            let entry = entry.map_err(PathError::Io)?;
            let name = match entry.file_name().into_string() {
                Ok(name) => name,
                Err(_) => continue,
            };
            let child = if shown_directory.ends_with('\\') {
                format!("{shown_directory}{name}")
            } else {
                format!("{shown_directory}\\{name}")
            };
            if self.find(&child).is_err() {
                continue;
            }
            let file_type = entry.file_type().map_err(PathError::Io)?;
            let metadata = entry.metadata().map_err(PathError::Io)?;
            let hidden = name.starts_with('.');
            visible.push(DirectoryEntry {
                name,
                path: entry.path(),
                file_type,
                size: metadata.len(),
                modified: metadata.modified().ok(),
                created: metadata.created().ok(),
                accessed: metadata.accessed().ok(),
                hidden,
            });
        }
        let existing = visible
            .iter()
            .map(|entry| fold(entry.name.as_bytes()))
            .collect::<std::collections::BTreeSet<_>>();
        for (name, native) in self.mounts.mounted_children(&virtual_directory) {
            if existing.contains(&fold(name.as_bytes())) {
                continue;
            }
            let Some(native) = native else {
                continue;
            };
            let metadata = fs::metadata(&native).map_err(PathError::Io)?;
            if !metadata.is_dir() {
                continue;
            }
            let hidden = name.starts_with('.');
            visible.push(DirectoryEntry {
                name,
                path: native,
                file_type: metadata.file_type(),
                size: metadata.len(),
                modified: metadata.modified().ok(),
                created: metadata.created().ok(),
                accessed: metadata.accessed().ok(),
                hidden,
            });
        }

        Ok(visible)
    }

    pub(crate) fn available_bytes(&self, typed: &str) -> Result<u64, PathError> {
        let native = self.native(typed)?;
        crate::platform::available_bytes(&native).map_err(PathError::Io)
    }

    /// `CD`: sets the directory of the drive in `typed`, and with `switch` also
    /// makes that drive the current one.
    pub fn change_directory(&mut self, typed: &str, switch: bool) -> Result<(), PathError> {
        let (native, path) = self.find(typed)?;
        match native.metadata() {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(PathError::NotADirectory),
            Err(_) => return Err(PathError::NoSuchPath),
        }
        if switch || path.drive == self.current {
            env::set_current_dir(&native).map_err(|_| PathError::NoSuchPath)?;
            self.current = path.drive;
        }
        self.directories.insert(path.drive, path);
        Ok(())
    }

    /// `X:` makes a drive the current one.
    pub fn switch(&mut self, drive: char) -> Result<(), PathError> {
        let directory = self.directory_on(drive)?.to_string();
        self.change_directory(&directory, true)
    }

    /// The native path, and the Windows path with the names as they are on disk.
    fn find(&self, typed: &str) -> Result<(PathBuf, VirtualPath), PathError> {
        if let Some(drive) = split_drive(typed).0 {
            if !self.mounts.has_drive(drive) {
                return Err(PathError::NoSuchDrive);
            }
        }

        let mut path = VirtualPath::resolve(typed, self.current, |drive| self.directory(drive))
            .ok_or(PathError::NoSuchPath)?;
        let (root, depth) = self
            .mounts
            .native_root(&mut path)
            .ok_or(PathError::NoSuchPath)?;
        let (native, found) =
            lookup::find(root, &path.names[depth..]).map_err(|error| match error {
                lookup::LookupError::Ambiguous(name) => PathError::Ambiguous(name),
                lookup::LookupError::Io(error) => PathError::Io(error),
            })?;
        path.names.splice(depth.., found);
        Ok((native, path))
    }
}

#[cfg(test)]
mod tests {
    use super::Drives;
    use crate::mappings::{Home, MountTable};
    use std::fs;

    #[test]
    fn visible_entries_include_basic_metadata() {
        let root =
            std::env::temp_dir().join(format!("bat-drive-entry-metadata-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("file.txt"), b"12345").unwrap();
        let mut mounts = MountTable::default();
        mounts
            .apply_options(&[format!("W={}", root.display())], &Home(None))
            .unwrap();
        let (drives, _) = Drives::new(mounts, Some(&root), None).unwrap();
        let entries = drives.entries("W:\\").unwrap();
        let entry = entries
            .iter()
            .find(|entry| entry.name == "file.txt")
            .unwrap();
        assert_eq!(entry.size, 5);
        assert!(entry.file_type.is_file());
        assert!(entry.modified.is_some());
    }
}
