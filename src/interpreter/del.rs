//! The `DEL`/`ERASE` command.

use super::r#for::wildcard_matches;
use super::{help, input, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"DEL [/F] [/P] [/Q] [/A[:H|-H]] file [...]\n\
DEL [/F] [/P] [/Q] [/A[:H|-H]] [/S] pattern [...]\n\
ERASE [/F] [/P] [/Q] [/A[:H|-H]] [/S] pattern [...]\n\
\n\
Deletes one regular file or all regular-file matches of one pattern.\n\
\n\
  file     Relative, drive-qualified or absolute virtual file path.\n\
  pattern  One filename pattern containing * or ?. Multiple operands may be used.\n\
  /F       Force policy; host filesystem permissions still apply.\n\
  /P       Ask for confirmation before each selected regular file.\n\
  /Q       Quiet mode; the implemented subset is already non-interactive.\n\
  /S       Apply pattern in visible subdirectories without following symlinks.\n\
  /A       Include hidden matches; /A:H selects hidden, /A:-H visible.\n\
\n\
Deletion is silent and case-insensitive. Matching symlink entries are removed\n\
without following them; directories are skipped.\n\
\n\
Recursive patterns, directory operands, prompts, flags, attributes and recursive\n\
deletion are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"DEL");
    }
    if argument.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let mut files = Vec::new();
    let mut recursive = false;
    let mut prompt = false;
    let mut quiet = false;
    let mut attributes: Option<Option<bool>> = Some(Some(false));
    for operand in operands {
        if operand.eq_ignore_ascii_case(b"/F") {
            continue;
        } else if operand.eq_ignore_ascii_case(b"/P") {
            prompt = true;
            continue;
        } else if operand.eq_ignore_ascii_case(b"/Q") {
            quiet = true;
            continue;
        } else if operand.eq_ignore_ascii_case(b"/A") {
            attributes = None;
            continue;
        } else if operand.eq_ignore_ascii_case(b"/A:H") {
            attributes = Some(Some(true));
            continue;
        } else if operand.eq_ignore_ascii_case(b"/A:-H") {
            attributes = Some(Some(false));
            continue;
        } else if operand.eq_ignore_ascii_case(b"/S") {
            recursive = true;
            continue;
        }
        if operand.starts_with(b"/") {
            session.fail("DEL option is not supported yet.");
            return Ok(());
        }
        files.push(operand);
    }
    if files.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    prompt &= !quiet;
    session.set_status(0);
    for file in files {
        let typed = match paths::without_quotes(&file) {
            Ok(typed) => typed,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        if recursive {
            delete_recursive(session, &typed, prompt, attributes)?;
        } else if typed.contains(['*', '?']) {
            delete_pattern(session, &typed, prompt, attributes)?;
        } else {
            delete_file(session, &typed, prompt, !quiet, attributes)?;
        }
        if session.status() != 0 {
            return Ok(());
        }
    }
    Ok(())
}

fn delete_file(
    session: &mut Session,
    typed: &str,
    prompt: bool,
    confirm_directory: bool,
    attributes: Option<Option<bool>>,
) -> io::Result<()> {
    let native = match session.drives.native(typed) {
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
    if metadata.is_dir() {
        return delete_directory(session, typed, prompt, confirm_directory, attributes);
    }
    if !metadata.is_file() && !metadata.file_type().is_symlink() {
        session.fail(&PathError::NoSuchPath.to_string());
        return Ok(());
    }
    if prompt && !confirm_file(session, typed)? {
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

fn delete_directory(
    session: &mut Session,
    typed: &str,
    prompt_each: bool,
    confirm_directory: bool,
    attributes: Option<Option<bool>>,
) -> io::Result<()> {
    let shown = match session.drives.shown(typed) {
        Ok(shown) => shown,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if confirm_directory
        && !input::confirm(
            session,
            format!("{shown}\\*, Are you sure (Y/N)? ").as_bytes(),
        )?
    {
        return Ok(());
    }
    let entries = match session.entries(typed) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error);
            return Ok(());
        }
    };
    let mut files = entries
        .into_iter()
        .filter(|entry| {
            (entry.file_type.is_file() || entry.file_type.is_symlink())
                && attribute_selected(entry.hidden, attributes)
        })
        .collect::<Vec<_>>();
    files.sort_by_key(|entry| fold(entry.name.as_bytes()));
    for entry in files {
        if prompt_each && !confirm_file(session, &entry.name)? {
            continue;
        }
        if let Err(error) = fs::remove_file(entry.path) {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
    }
    Ok(())
}

fn delete_pattern(
    session: &mut Session,
    typed: &str,
    prompt: bool,
    attributes: Option<Option<bool>>,
) -> io::Result<()> {
    let Some((directory, pattern)) = split_pattern(typed) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let entries = match session.entries(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error);
            return Ok(());
        }
    };
    let mut files = Vec::new();
    for entry in entries {
        if (entry.file_type.is_file() || entry.file_type.is_symlink())
            && attribute_selected(entry.hidden, attributes)
            && wildcard_matches(pattern, &entry.name)
        {
            files.push((entry.name, entry.path));
        }
    }
    files.sort_by_key(|(name, _)| fold(name.as_bytes()));
    for (name, file) in files {
        if prompt && !confirm_file(session, &name)? {
            continue;
        }
        if let Err(error) = fs::remove_file(file) {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
    }
    session.set_status(0);
    Ok(())
}

fn delete_recursive(
    session: &mut Session,
    typed: &str,
    prompt: bool,
    attributes: Option<Option<bool>>,
) -> io::Result<()> {
    let Some((directory, pattern)) = split_pattern_or_name(typed) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    delete_recursive_in(session, directory, pattern, prompt, attributes)?;
    session.set_status(0);
    Ok(())
}

fn delete_recursive_in(
    session: &mut Session,
    directory: &str,
    pattern: &str,
    prompt: bool,
    attributes: Option<Option<bool>>,
) -> io::Result<()> {
    let entries = match session.entries(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error);
            return Ok(());
        }
    };
    for entry in entries.iter() {
        if (entry.file_type.is_file() || entry.file_type.is_symlink())
            && attribute_selected(entry.hidden, attributes)
            && wildcard_matches(pattern, &entry.name)
        {
            if prompt && !confirm_file(session, &entry.name)? {
                continue;
            }
            if let Err(error) = fs::remove_file(&entry.path) {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        }
    }
    for entry in entries {
        if entry.file_type.is_dir() {
            let child = if directory.ends_with('\\') {
                format!("{directory}{}", entry.name)
            } else {
                format!("{directory}\\{}", entry.name)
            };
            delete_recursive_in(session, &child, pattern, prompt, attributes)?;
        }
    }
    Ok(())
}

fn attribute_selected(hidden: bool, selection: Option<Option<bool>>) -> bool {
    match selection {
        None | Some(None) => true,
        Some(Some(wanted)) => hidden == wanted,
    }
}

fn confirm_file(session: &Session, name: &str) -> io::Result<bool> {
    input::confirm(session, format!("Delete {name} (Y/N)? ").as_bytes())
}

fn split_pattern_or_name(typed: &str) -> Option<(&str, &str)> {
    if let Some((directory, pattern)) = split_pattern(typed) {
        return Some((directory, pattern));
    }
    let slash = typed.rfind(['\\', '/']);
    match slash {
        Some(index) => Some((
            if index == 0 { "\\" } else { &typed[..index] },
            &typed[index + 1..],
        )),
        None => Some((".", typed)),
    }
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
