//! A full Windows path, such as `C:\Users\me`, without a native counterpart yet.

use std::fmt;

/// Characters that Windows does not accept in a file name.
const NOT_IN_NAMES: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const SEPARATOR: char = '\\';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualPath {
    /// An uppercase letter.
    pub drive: char,
    /// The directories and file below the root; no `.` or `..`.
    pub names: Vec<String>,
}

impl VirtualPath {
    pub fn root(drive: char) -> Self {
        Self { drive: drive.to_ascii_uppercase(), names: Vec::new() }
    }

    /// Makes `typed` a full path. `directory_of` gives the current directory of
    /// a drive, for relative paths such as `x`, `..` or `C:x`. `None` if this
    /// is not a path that Windows can write; network paths are not supported.
    pub fn resolve(
        typed: &str,
        current_drive: char,
        directory_of: impl Fn(char) -> Self,
    ) -> Option<Self> {
        let typed = typed.replace('/', "\\");
        if typed.starts_with("\\\\") {
            return None;
        }
        let (drive, rest) = split_drive(&typed);
        let drive = drive.unwrap_or(current_drive).to_ascii_uppercase();
        let mut path =
            if rest.starts_with(SEPARATOR) { Self::root(drive) } else { directory_of(drive) };
        for name in rest.split(SEPARATOR) {
            match name {
                "" | "." => {}
                // The root is its own parent.
                ".." => drop(path.names.pop()),
                _ if is_name(name) => path.names.push(name.to_owned()),
                _ => return None,
            }
        }
        Some(path)
    }
}

impl fmt::Display for VirtualPath {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}:{SEPARATOR}{}", self.drive, self.names.join("\\"))
    }
}

/// The drive letter in front of a path, if it has one, and the rest.
pub fn split_drive(path: &str) -> (Option<char>, &str) {
    let mut characters = path.chars();
    match (characters.next(), characters.next()) {
        (Some(drive), Some(':')) if drive.is_ascii_alphabetic() => {
            (Some(drive), characters.as_str())
        }
        _ => (None, path),
    }
}

/// Whether Windows accepts this as the name of one file or directory.
pub fn is_name(name: &str) -> bool {
    !["", ".", ".."].contains(&name)
        && !name.contains(|c: char| c.is_control() || NOT_IN_NAMES.contains(&c))
}
