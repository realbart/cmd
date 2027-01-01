//! The `TYPE` command.

use super::r#for::wildcard_matches;
use super::{help, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"TYPE [drive:][path]file [...]\n\
\n\
Writes one regular file byte-for-byte to standard output.\n\
\n\
  file  One or more relative, drive-qualified or absolute virtual paths.\n\
        A path may contain one filename * or ? pattern.\n\
\n\
Files are written in argument order. No separator or newline is added.\n\
\n\
DOS devices and code-page conversion are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"TYPE");
    }
    let Some(files) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    if files.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    for argument in files {
        let typed = match paths::without_quotes(&argument) {
            Ok(typed) => typed,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        if typed.contains(['*', '?']) {
            let Some((directory, pattern)) = split_pattern(&typed) else {
                session.fail(SYNTAX_ERROR);
                return Ok(());
            };
            let mut entries = match session.entries(directory) {
                Ok(entries) => entries,
                Err(error) => {
                    session.fail(&error);
                    return Ok(());
                }
            };
            entries.sort_by_key(|entry| fold(entry.name.as_bytes()));
            let mut matched = false;
            for entry in entries {
                if !entry.hidden
                    && entry.file_type.is_file()
                    && wildcard_matches(pattern, &entry.name)
                {
                    matched = true;
                    let bytes = match fs::read(&entry.path) {
                        Ok(bytes) => bytes,
                        Err(error) => {
                            session.fail(&path_error(PathError::Io(error)));
                            return Ok(());
                        }
                    };
                    session.print(&bytes)?;
                }
            }
            if !matched {
                session.fail(&PathError::NoSuchPath.to_string());
                return Ok(());
            }
            continue;
        }
        let native = match session.drives.native(&typed) {
            Ok(native) => native,
            Err(error) => {
                session.fail(&path_error(error));
                return Ok(());
            }
        };
        match fs::metadata(&native) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => {
                session.fail(&PathError::NoSuchPath.to_string());
                return Ok(());
            }
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        }
        let bytes = match fs::read(&native) {
            Ok(bytes) => bytes,
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        };
        session.print(&bytes)?;
    }
    session.set_status(0);
    Ok(())
}

fn split_pattern(path: &str) -> Option<(&str, &str)> {
    let slash = path.rfind(['\\', '/']);
    let (directory, pattern) = match slash {
        Some(index) => (&path[..index], &path[index + 1..]),
        None => (".", path),
    };
    (!pattern.is_empty() && pattern.contains(['*', '?']))
        .then_some((if directory.is_empty() { "." } else { directory }, pattern))
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        error => error.to_string(),
    }
}
