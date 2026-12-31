//! The `CD`/`CHDIR` command and drive selection.

use super::session::Session;
use super::{help, paths};
use crate::drives::PathError;
use crate::virtual_path::split_drive;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"CD [/D] [path]\n\
CHDIR [/D] [path]\n\
\n\
Displays the current directory when path is omitted. Changes the current\n\
directory.\n\
\n\
  /D      Select a different drive before changing directory.\n\
  path    Relative or absolute virtual path to use.\n\
  C:      Select drive C:'s remembered current directory.\n\
\n\
Remembered-directory behavior is still limited to the directories represented\n\
by the active drive mappings.\n";

pub fn switch_drive(session: &mut Session, drive: char) {
    session.set_status(0);
    let switched = session.drives.switch(drive);
    after_path_change(session, switched);
}

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    if rest.trim_ascii().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"CD");
    }
    session.set_status(0);
    let (argument, switch) = split_drive_switch(rest);
    let typed = match paths::without_quotes(argument) {
        Ok(typed) => typed,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let shown = match split_drive(&typed) {
        (None, "") => Ok(session.drives.current()),
        (Some(drive), "") if !switch => session.drives.directory_on(drive),
        _ => {
            let changed = session.drives.change_directory(&typed, switch);
            after_path_change(session, changed);
            return Ok(());
        }
    };
    match shown {
        Ok(directory) => session.print(format!("{directory}\n").as_bytes())?,
        Err(error) => session.fail(&error.to_string()),
    }
    Ok(())
}

fn after_path_change(session: &mut Session, result: Result<(), PathError>) {
    match result {
        Ok(()) => session.update_current_directory(),
        Err(error) => session.fail(&error.to_string()),
    }
}

fn split_drive_switch(rest: &[u8]) -> (&[u8], bool) {
    let argument = rest.trim_ascii();
    match argument
        .strip_prefix(b"/d")
        .or_else(|| argument.strip_prefix(b"/D"))
    {
        Some(after) if after.first().is_none_or(u8::is_ascii_whitespace) => {
            (after.trim_ascii_start(), true)
        }
        _ => (argument, false),
    }
}
