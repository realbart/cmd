//! The `MOVE` command.

use super::copy::copy_one;
use super::r#for::wildcard_matches;
use super::{help, input, mklink, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";
const SUCCESS: &[u8] = b"        1 file(s) moved.\n";
const DIRECTORY_SUCCESS: &[u8] = b"        1 dir(s) moved.\n";

pub(super) const HELP_TEXT: &[u8] = b"MOVE [/Y | /-Y] source target\n\
\n\
Moves or renames one regular file on the same filesystem.\n\
\n\
  /Y      Replace an existing regular destination file.\n\
  /-Y     Ask before replacing an existing regular destination file.\n\
  source  Existing regular file or directory to move.\n\
  target  Destination, or existing directory receiving the basename.\n\
\n\
Without /Y an existing target file is not overwritten.\n\
\n\
Multiple explicit sources and cross-filesystem directory moves are not\n\
supported yet. Regular files are copied then removed across filesystems.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"MOVE");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let mut overwrite = false;
    let mut prompt_overwrite = false;
    let mut files = Vec::new();
    for operand in operands {
        if operand.eq_ignore_ascii_case(b"/Y") {
            overwrite = true;
            prompt_overwrite = false;
        } else if operand.eq_ignore_ascii_case(b"/-Y") {
            overwrite = false;
            prompt_overwrite = true;
        } else if operand.starts_with(b"/") {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        } else {
            files.push(operand);
        }
    }
    if files.len() != 2 {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    let source = match paths::without_quotes(&files[0]) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target = match paths::without_quotes(&files[1]) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target = match session.drives.native(&target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if source.contains(['*', '?']) {
        return move_pattern(session, &source, target, overwrite, prompt_overwrite);
    }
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
    if !source_metadata.is_file()
        && !source_metadata.is_dir()
        && !source_metadata.file_type().is_symlink()
    {
        session.fail(&PathError::NoSuchPath.to_string());
        return Ok(());
    }
    let mut target = target;
    if target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
        let Some(name) = source.file_name() else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        target.push(name);
    }

    fn move_pattern(
        session: &mut Session,
        source: &str,
        target: std::path::PathBuf,
        overwrite: bool,
        prompt_overwrite: bool,
    ) -> io::Result<()> {
        if !target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
            session.fail("The wildcard target must be an existing directory.");
            return Ok(());
        }
        let slash = source.rfind(['\\', '/']);
        let (directory, pattern) = slash.map_or((".", source), |index| {
            (&source[..index], &source[index + 1..])
        });
        let entries = match session.entries(directory) {
            Ok(entries) => entries,
            Err(error) => {
                session.fail(&error);
                return Ok(());
            }
        };
        let mut matches = entries
            .into_iter()
            .filter(|entry| !entry.hidden && wildcard_matches(pattern, &entry.name))
            .collect::<Vec<_>>();
        matches.sort_by_key(|entry| fold(entry.name.as_bytes()));
        if matches.is_empty() {
            session.fail("The system cannot find the path specified.");
            return Ok(());
        }
        let count = matches.len();
        for entry in matches {
            let destination = target.join(&entry.name);
            if !may_replace_target(session, &destination, overwrite, prompt_overwrite)? {
                return Ok(());
            }
            let source_metadata = match fs::symlink_metadata(&entry.path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    session.fail(&move_error(error));
                    return Ok(());
                }
            };
            let moved = if entry.file_type.is_file() {
                move_regular_file(session, &entry.path, &destination)
            } else {
                fs::rename(&entry.path, &destination)
                    .map(|_| true)
                    .unwrap_or_else(|error| {
                        session.fail(&move_error(error));
                        false
                    })
            };
            if !moved {
                return Ok(());
            }
            if let Err(error) =
                mklink::refresh_record_after_rename(session, &destination, &source_metadata)
            {
                session.fail(&format!(
                    "The entry was moved, but its link metadata could not be updated: {error}"
                ));
                return Ok(());
            }
            if let Err(error) = session.refresh_hidden_attribute(&destination, &source_metadata) {
                session.fail(&format!(
                    "The entry was moved, but its attribute state could not be updated: {error}"
                ));
                return Ok(());
            }
        }
        session.set_status(0);
        session.print(format!("        {count} file(s) moved.\n").as_bytes())
    }
    if !may_replace_target(session, &target, overwrite, prompt_overwrite)? {
        return Ok(());
    }
    let moved = if source_metadata.is_file() {
        move_regular_file(session, &source, &target)
    } else if source_metadata.is_dir() {
        move_directory(session, &source, &target)
    } else {
        fs::rename(&source, &target)
            .map(|_| true)
            .unwrap_or_else(|error| {
                session.fail(&move_error(error));
                false
            })
    };
    if !moved {
        return Ok(());
    }
    if let Err(error) = mklink::refresh_record_after_rename(session, &target, &source_metadata) {
        session.fail(&format!(
            "The entry was moved, but its link metadata could not be updated: {error}"
        ));
        return Ok(());
    }
    if let Err(error) = session.refresh_hidden_attribute(&target, &source_metadata) {
        session.fail(&format!(
            "The entry was moved, but its attribute state could not be updated: {error}"
        ));
        return Ok(());
    }
    session.set_status(0);
    session.print(if source_metadata.is_dir() {
        DIRECTORY_SUCCESS
    } else {
        SUCCESS
    })
}

fn move_directory(
    session: &mut Session,
    source: &std::path::Path,
    target: &std::path::Path,
) -> bool {
    match fs::rename(source, target) {
        Ok(()) => true,
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            if let Err(error) = validate_directory_tree(source) {
                session.fail(&error.to_string());
                return false;
            }
            if let Err(error) = fs::create_dir(target) {
                session.fail(&format!(
                    "The destination directory could not be created: {error}"
                ));
                return false;
            }
            if !copy_directory_tree(session, source, target) {
                return false;
            }
            match fs::remove_dir_all(source) {
                Ok(()) => true,
                Err(error) => {
                    session.fail(&format!(
                        "The destination directory was copied, but the source tree could not be removed: {error}"
                    ));
                    false
                }
            }
        }
        Err(error) => {
            session.fail(&move_error(error));
            false
        }
    }
}

fn validate_directory_tree(source: &std::path::Path) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            return Err(io::Error::other(
                "Cross-filesystem MOVE cannot copy a symlink inside a directory.",
            ));
        }
        if file_type.is_dir() {
            validate_directory_tree(&entry.path())?;
        } else if !file_type.is_file() {
            return Err(io::Error::other(
                "Cross-filesystem MOVE cannot copy a special file.",
            ));
        }
    }
    Ok(())
}

fn copy_directory_tree(
    session: &mut Session,
    source: &std::path::Path,
    target: &std::path::Path,
) -> bool {
    let entries = match fs::read_dir(source) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&format!("Cannot read the source directory tree: {error}"));
            return false;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                session.fail(&format!("Cannot read the source directory entry: {error}"));
                return false;
            }
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                session.fail(&format!(
                    "Cannot inspect the source directory entry: {error}"
                ));
                return false;
            }
        };
        let destination = target.join(entry.file_name());
        if file_type.is_dir() {
            if let Err(error) = fs::create_dir(&destination) {
                session.fail(&format!(
                    "The partial destination remains because a directory could not be created: {error}"
                ));
                return false;
            }
            if !copy_directory_tree(session, &entry.path(), &destination) {
                return false;
            }
        } else if file_type.is_file() {
            if !copy_one(session, &entry.path(), &destination, false, false, false) {
                return false;
            }
        } else {
            session.fail("The partial destination remains because the source changed during MOVE.");
            return false;
        }
    }
    true
}

fn may_replace_target(
    session: &mut Session,
    target: &std::path::Path,
    overwrite: bool,
    prompt_overwrite: bool,
) -> io::Result<bool> {
    let metadata = match fs::symlink_metadata(target) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(false);
        }
    };
    if metadata.is_dir() || metadata.file_type().is_symlink() {
        session.fail("The target cannot be replaced.");
        return Ok(false);
    }
    if overwrite {
        return Ok(true);
    }
    if prompt_overwrite {
        let name = target
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_default();
        if input::confirm(session, format!("Overwrite {name} (Y/N)? ").as_bytes())? {
            return Ok(true);
        }
        session.set_status(1);
        session.set_command_succeeded(false);
        return Ok(false);
    }
    session.fail("The target file already exists.");
    Ok(false)
}

fn move_regular_file(
    session: &mut Session,
    source: &std::path::Path,
    target: &std::path::Path,
) -> bool {
    match fs::rename(source, target) {
        Ok(()) => true,
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            if !copy_one(session, source, target, false, false, false) {
                return false;
            }
            match fs::remove_file(source) {
                Ok(()) => true,
                Err(error) => {
                    session.fail(&format!(
                        "The destination was copied, but the source could not be removed: {error}"
                    ));
                    false
                }
            }
        }
        Err(error) => {
            session.fail(&move_error(error));
            false
        }
    }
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
