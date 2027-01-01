//! The `RD`/`RMDIR` command.

use super::{help, input, paths, session::Session};
use crate::drives::PathError;
use std::fs;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"RD [drive:]path [...]\n\
RMDIR [drive:]path [...]\n\
RD /S /Q [drive:]path [...]\n\
\n\
Removes one existing empty directory.\n\
\n\
  path  Virtual directory path to remove. Multiple paths may be supplied.\n\
\n\
  /S  Remove the directory tree recursively.\n\
  /Q  Suppress the recursive confirmation prompt; requires /S.\n\
\n\
Without /Q, /S asks before each directory tree. Files, symlinks and the current\n\
directory cannot be removed.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"RD");
    }
    if argument.is_empty() {
        session.fail("The syntax of the command is incorrect.");
        return Ok(());
    }
    let mut recursive = false;
    let mut quiet = false;
    let Some(operands) = paths::file_operands(argument) else {
        session.fail("The syntax of the command is incorrect.");
        return Ok(());
    };
    let mut paths = Vec::new();
    for operand in operands {
        if operand.eq_ignore_ascii_case(b"/S") {
            recursive = true;
        } else if operand.eq_ignore_ascii_case(b"/Q") {
            quiet = true;
        } else if operand.starts_with(b"/") {
            session.fail("RD option is not supported yet.");
            return Ok(());
        } else {
            paths.push(operand);
        }
    }
    if !recursive && quiet {
        session.fail("/Q requires /S.");
        return Ok(());
    }
    if paths.is_empty() {
        session.fail("The syntax of the command is incorrect.");
        return Ok(());
    }
    let mut denied = false;
    for path in paths {
        let path = match paths::without_quotes(&path) {
            Ok(path) => path,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        if recursive
            && !quiet
            && !input::confirm(session, format!("Remove {path} (Y/N)? ").as_bytes())?
        {
            denied = true;
            continue;
        }
        if !remove_directory(session, &path, recursive) {
            return Ok(());
        }
    }
    if denied {
        session.set_status(1);
        session.set_command_succeeded(false);
    } else {
        session.set_status(0);
    }
    Ok(())
}

fn remove_directory(session: &mut Session, path: &str, recursive: bool) -> bool {
    let native = match session.drives.native(path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    };
    let metadata = match fs::symlink_metadata(&native) {
        Ok(metadata) => metadata,
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    };
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        session.fail(&PathError::NotADirectory.to_string());
        return false;
    }
    let current = session.drives.native(&session.drives.current().to_string());
    if current
        .as_ref()
        .is_ok_and(|current| current.starts_with(&native))
    {
        session
            .fail("The process can't access the file because it is being used by another process.");
        return false;
    }
    let result = if recursive {
        fs::remove_dir_all(&native)
    } else {
        fs::remove_dir(&native)
    };
    match result {
        Ok(()) => true,
        Err(error) => {
            session.fail(&error.to_string());
            false
        }
    }
}
