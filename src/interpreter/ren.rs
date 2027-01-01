//! The `REN`/`RENAME` command.

use super::{help, mklink, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"REN [drive:][path]old-name new-name\n\
RENAME [drive:][path]old-name new-name\n\
\n\
Renames one file or directory without moving it to another directory.\n\
\n\
  old-name  Source file or directory, with optional path.\n\
  new-name  New name only; drive and path separators are rejected.\n\
\n\
Existing targets are not overwritten. Wildcard substitution and case-only\n\
rename rules are limited; case-only rename remains open.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"REN");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    if operands.len() != 2 {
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
    let new_name = match paths::without_quotes(&operands[1]) {
        Ok(new_name) => new_name,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    if new_name.is_empty()
        || new_name.contains(['\\', '/', ':'])
        || (!source.contains(['*', '?']) && new_name.contains(['*', '?']))
    {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    if source.contains(['*', '?']) {
        return rename_pattern(session, &source, &new_name);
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
        Err(_) => {
            session.fail("The system cannot find the path specified.");
            return Ok(());
        }
    };
    let Some(parent) = source.parent() else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let target = parent.join(new_name);
    if is_other_existing_target(&source, &target) {
        session.fail("Duplicate file name or file not found");
        return Ok(());
    }
    match fs::rename(&source, &target) {
        Ok(()) => {
            if let Err(error) =
                mklink::refresh_record_after_rename(session, &target, &source_metadata)
            {
                session.fail(&format!(
                    "The entry was renamed, but its link metadata could not be updated: {error}"
                ));
                return Ok(());
            }
            if let Err(error) = session.refresh_hidden_attribute(&target, &source_metadata) {
                session.fail(&format!(
                    "The entry was renamed, but its attribute state could not be updated: {error}"
                ));
                return Ok(());
            }
            session.set_status(0);
            Ok(())
        }
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            Ok(())
        }
    }
}

fn rename_pattern(session: &mut Session, source: &str, new_pattern: &str) -> io::Result<()> {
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
        .filter_map(|entry| {
            if entry.hidden {
                return None;
            }
            let captures = wildcard_captures(pattern, &entry.name)?;
            Some((entry, captures))
        })
        .collect::<Vec<_>>();
    matches.sort_by_key(|(entry, _)| fold(entry.name.as_bytes()));
    if matches.is_empty() {
        session.fail("The system cannot find the path specified.");
        return Ok(());
    }
    for (entry, captures) in matches {
        let Some(name) = substitute_pattern(new_pattern, &captures) else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        let target = entry
            .path
            .parent()
            .expect("directory entry has a parent")
            .join(&name);
        if is_other_existing_target(&entry.path, &target) {
            session.fail("Duplicate file name or file not found");
            return Ok(());
        }
        let metadata = match fs::symlink_metadata(&entry.path) {
            Ok(metadata) => metadata,
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        };
        if let Err(error) = fs::rename(&entry.path, &target) {
            session.fail(&path_error(PathError::Io(error)));
            return Ok(());
        }
        if let Err(error) = mklink::refresh_record_after_rename(session, &target, &metadata) {
            session.fail(&format!(
                "The entry was renamed, but its link metadata could not be updated: {error}"
            ));
            return Ok(());
        }
        if let Err(error) = session.refresh_hidden_attribute(&target, &metadata) {
            session.fail(&format!(
                "The entry was renamed, but its attribute state could not be updated: {error}"
            ));
            return Ok(());
        }
    }
    session.set_status(0);
    Ok(())
}

fn is_other_existing_target(source: &std::path::Path, target: &std::path::Path) -> bool {
    if fs::symlink_metadata(target).is_err() {
        return false;
    }
    source
        .canonicalize()
        .ok()
        .zip(target.canonicalize().ok())
        .is_none_or(|(source, target)| source != target)
}

fn wildcard_captures(pattern: &str, name: &str) -> Option<Vec<(u8, Vec<u8>)>> {
    fn visit(pattern: &[u8], name: &[u8], captures: &mut Vec<(u8, Vec<u8>)>) -> bool {
        let Some((&part, rest)) = pattern.split_first() else {
            return name.is_empty();
        };
        match part {
            b'*' => {
                let checkpoint = captures.len();
                for length in (0..=name.len()).rev() {
                    captures.truncate(checkpoint);
                    captures.push((b'*', name[..length].to_vec()));
                    if visit(rest, &name[length..], captures) {
                        return true;
                    }
                }
                false
            }
            b'?' => {
                if name.is_empty() {
                    false
                } else {
                    captures.push((b'?', vec![name[0]]));
                    visit(rest, &name[1..], captures)
                }
            }
            literal => {
                name.first()
                    .is_some_and(|actual| actual.eq_ignore_ascii_case(&literal))
                    && visit(rest, &name[1..], captures)
            }
        }
    }
    let mut captures = Vec::new();
    visit(pattern.as_bytes(), name.as_bytes(), &mut captures).then_some(captures)
}

fn substitute_pattern(pattern: &str, captures: &[(u8, Vec<u8>)]) -> Option<String> {
    let mut next = captures.iter();
    let mut output = Vec::new();
    for byte in pattern.bytes() {
        if byte == b'*' || byte == b'?' {
            let (_, captured) = next.find(|(kind, _)| *kind == byte)?;
            output.extend_from_slice(captured);
        } else {
            output.push(byte);
        }
    }
    String::from_utf8(output).ok()
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        error => error.to_string(),
    }
}
