//! The `DEL`/`ERASE` command.

use super::r#for::wildcard_matches;
use super::{help, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"DEL file\n\
ERASE file\n\
\n\
Deletes one regular file or all regular-file matches of one pattern.\n\
\n\
  file     Relative, drive-qualified or absolute virtual file path.\n\
  pattern  One filename pattern containing * or ?.\n\
\n\
Deletion is silent and case-insensitive. Matching directories and symlinks are\n\
skipped.\n\
\n\
Multiple names, recursive patterns, directory operands, prompts, flags, attributes and\n\
recursive deletion are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"DEL");
    }
    if argument.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    if argument.starts_with(b"/") {
        session.fail("DEL flags are not supported yet.");
        return Ok(());
    }
    let typed = match paths::without_quotes(argument) {
        Ok(typed) => typed,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    if typed.contains(['*', '?']) {
        return delete_pattern(session, &typed);
    }
    let native = match session.drives.native(&typed) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    let metadata = match fs::symlink_metadata(&native) {
        Ok(metadata) => metadata,
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        session.fail(&PathError::NoSuchPath.to_string());
        return Ok(());
    }
    match fs::remove_file(native) {
        Ok(()) => {
            session.set_status(0);
            Ok(())
        }
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            Ok(())
        }
    }
}

fn delete_pattern(session: &mut Session, typed: &str) -> io::Result<()> {
    let Some((directory, pattern)) = split_pattern(typed) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let entries = match session.drives.entries(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    let mut files = Vec::new();
    for entry in entries {
        if entry.file_type.is_file() && wildcard_matches(pattern, &entry.name) {
            files.push((entry.name, entry.path));
        }
    }
    files.sort_by_key(|(name, _)| fold(name.as_bytes()));
    for (_, file) in files {
        if let Err(error) = fs::remove_file(file) {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
    }
    session.set_status(0);
    Ok(())
}

fn split_pattern(typed: &str) -> Option<(&str, &str)> {
    let slash = typed.rfind(['\\', '/']);
    let (directory, pattern) = match slash {
        Some(index) => (&typed[..index], &typed[index + 1..]),
        None => (".", typed),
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
