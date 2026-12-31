//! The `TYPE` command.

use super::{help, paths, session::Session};
use crate::drives::PathError;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"TYPE [drive:][path]file\n\
\n\
Writes one regular file byte-for-byte to standard output.\n\
\n\
  file  Relative, drive-qualified or absolute virtual file path.\n\
\n\
No newline is added. The file is resolved through the current drive and\n\
virtual paths.\n\
\n\
Multiple input files, wildcards, DOS devices and code-page conversion are not\n\
supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"TYPE");
    }
    if argument.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    let typed = match paths::without_quotes(argument) {
        Ok(typed) => typed,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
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
    session.set_status(0);
    session.print(&bytes)
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        error => error.to_string(),
    }
}
