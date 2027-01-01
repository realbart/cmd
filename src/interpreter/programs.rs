//! Finding the host program that a command names, as cmd.exe does: in the current
//! directory and then in the directories of `PATH`, without regard to case.

use super::session::Session;
use super::PATH_VARIABLE;
use crate::drives::PathError;
use crate::platform;
use crate::search_path;
use crate::virtual_path::split_drive;
use std::io;
use std::path::PathBuf;

const COMMAND_EXTENSIONS: &[&str] = &[".COM", ".EXE", ".BAT", ".CMD"];

pub enum Missing {
    /// No file of that name.
    NotFound,
    /// There is a file, but it is not a program.
    NotExecutable(PathBuf),
    /// The name leads to a drive or names that cannot be used.
    Path(PathError),
    /// The session PATH is not representable as Windows text.
    InvalidPath,
}

pub fn find(session: &Session, name: &[u8]) -> Result<PathBuf, Missing> {
    let name = std::str::from_utf8(name).map_err(|_| Missing::NotFound)?;
    let is_path = name.contains(['\\', '/']) || split_drive(name).0.is_some();
    let base_candidates = if is_path {
        vec![name.to_owned()]
    } else {
        let path = session
            .variables
            .get(PATH_VARIABLE.as_bytes())
            .unwrap_or_default();
        let path = std::str::from_utf8(path).map_err(|_| Missing::InvalidPath)?;
        let listed = search_path::entries(path)
            .map(|directory| format!("{directory}\\{name}"))
            .collect::<Vec<_>>();
        std::iter::once(name.to_owned()).chain(listed).collect()
    };
    let mut candidates = Vec::new();
    for candidate in base_candidates {
        let extend = candidate
            .rsplit(['\\', '/'])
            .next()
            .is_some_and(|name| !name.contains('.'));
        candidates.push(candidate.clone());
        if extend {
            candidates.extend(
                COMMAND_EXTENSIONS
                    .iter()
                    .map(|extension| format!("{candidate}{extension}")),
            );
        }
    }
    let mut missing = Missing::NotFound;
    for candidate in candidates {
        let file = match session.drives.native(&candidate) {
            Ok(file) => file,
            // A file cannot contain a program, so it cannot hide a later entry.
            Err(PathError::Io(error))
                if !is_path && error.kind() == io::ErrorKind::NotADirectory =>
            {
                continue
            }
            Err(error @ (PathError::Ambiguous(_) | PathError::Io(_))) => {
                return Err(Missing::Path(error))
            }
            Err(error) if is_path => return Err(Missing::Path(error)),
            // cmd.exe passes over entries of `PATH` that lead nowhere.
            Err(_) => continue,
        };
        if platform::is_executable(&file) {
            return Ok(file);
        }
        if file.is_file() {
            missing = Missing::NotExecutable(file);
        }
    }
    Err(missing)
}
