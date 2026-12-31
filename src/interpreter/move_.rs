//! The `MOVE` command.

use super::{help, paths, session::Session};
use crate::drives::PathError;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";
const SUCCESS: &[u8] = b"        1 file(s) moved.\n";

pub(super) const HELP_TEXT: &[u8] = b"MOVE source target\n\
\n\
Moves or renames one regular file on the same filesystem.\n\
\n\
  source  Existing regular file to move.\n\
  target  Destination file, or existing directory receiving the basename.\n\
\n\
An existing target file is not overwritten.\n\
\n\
/Y, /-Y, wildcards, multiple sources, directory moves and cross-filesystem\n\
fallback are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"MOVE");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    if operands.len() != 2 || operands.iter().any(|word| word.starts_with(b"/")) {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    let source = match paths::without_quotes(&operands[0]) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target = match paths::without_quotes(&operands[1]) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let source = match session.drives.native(&source) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    let source_metadata = match fs::symlink_metadata(&source) {
        Ok(metadata) => metadata,
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
    };
    if !source_metadata.is_file() || source_metadata.file_type().is_symlink() {
        session.fail(&PathError::NoSuchPath.to_string());
        return Ok(());
    }
    let mut target = match session.drives.native(&target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
        let Some(name) = source.file_name() else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        target.push(name);
    }
    if fs::symlink_metadata(&target).is_ok() {
        session.fail("The target file already exists.");
        return Ok(());
    }
    if let Err(error) = fs::rename(&source, &target) {
        session.fail(&move_error(error));
        return Ok(());
    }
    session.set_status(0);
    session.print(SUCCESS)
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        error => error.to_string(),
    }
}

fn move_error(error: io::Error) -> String {
    if error.raw_os_error() == Some(libc::EXDEV) {
        "Moving across filesystems is not supported yet.".to_owned()
    } else {
        path_error(PathError::Io(error))
    }
}
