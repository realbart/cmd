//! The `MD`/`MKDIR` command.

use super::{help, paths, session::Session};
use std::fs;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"MD [drive:]path\n\
MKDIR [drive:]path\n\
\n\
Creates the named directory and missing intermediate directories.\n\
\n\
  path  Virtual path relative to the current drive or beginning with a drive.\n\
        Multiple paths may be supplied; quote a path that contains blanks.\n\
\n\
Existing files/directories and invalid names report an error.\n\
Command-extension-disabled behavior is not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"MD");
    }
    if argument.is_empty() {
        session.fail("The syntax of the command is incorrect.");
        return Ok(());
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail("The syntax of the command is incorrect.");
        return Ok(());
    };
    for operand in operands {
        let path = match paths::without_quotes(&operand) {
            Ok(path) => path,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        if !create_directory(session, &path) {
            return Ok(());
        }
    }
    session.set_status(0);
    Ok(())
}

fn create_directory(session: &mut Session, path: &str) -> bool {
    let native = match session.drives.native(path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    };
    if fs::symlink_metadata(&native).is_ok() {
        session.fail("A subdirectory or file already exists.");
        return false;
    }
    match fs::create_dir_all(native) {
        Ok(()) => true,
        Err(error) => {
            session.fail(&error.to_string());
            false
        }
    }
}
