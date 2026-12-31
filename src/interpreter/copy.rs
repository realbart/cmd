//! The `COPY` command.

use super::r#for::wildcard_matches;
use super::{help, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";
const SUCCESS: &[u8] = b"        1 file(s) copied.\n";

pub(super) const HELP_TEXT: &[u8] = b"COPY source target\n\
\n\
Copies one regular file or one source wildcard into an existing directory.\n\
\n\
  source  Regular file or one filename pattern containing * or ?.\n\
  target  Destination file, or existing directory receiving source names.\n\
\n\
Copy is byte-for-byte and replaces an existing regular target. Copying onto\n\
the source and replacing symlinks are refused.\n\
\n\
Switch options, wildcard destinations, multiple inputs, concatenation, devices,\n\
omitted targets, interactive prompts and text-mode copying are not supported\n\
yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"COPY");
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
    let mut target = match session.drives.native(&target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if source.contains(['*', '?']) {
        if !target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
            session.fail("The wildcard target must be an existing directory.");
            return Ok(());
        }
        return copy_pattern(session, &source, &target);
    }
    let source = match regular_source(session, &source) {
        Some(source) => source,
        None => return Ok(()),
    };
    if target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
        let Some(name) = source.file_name() else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        target.push(name);
    }
    if !copy_one(session, &source, &target) {
        return Ok(());
    }
    session.set_status(0);
    session.print(SUCCESS)
}

fn copy_pattern(session: &mut Session, source: &str, target: &std::path::Path) -> io::Result<()> {
    let Some((directory, pattern, shown_prefix)) = split_pattern(source) else {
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
    let mut matches = Vec::new();
    for entry in entries {
        if entry.file_type.is_file() && wildcard_matches(pattern, &entry.name) {
            matches.push((entry.name, entry.path));
        }
    }
    matches.sort_by_key(|(name, _)| fold(name.as_bytes()));
    if matches.is_empty() {
        session.fail("The system cannot find the file specified.");
        return Ok(());
    }
    let mut output = Vec::new();
    for (name, source) in matches.iter() {
        let target = target.join(name);
        if !copy_one(session, source, &target) {
            return Ok(());
        }
        output.extend_from_slice(shown_prefix.as_bytes());
        output.extend_from_slice(name.as_bytes());
        output.push(b'\n');
    }
    output.extend_from_slice(format!("        {} file(s) copied.\n", matches.len()).as_bytes());
    session.set_status(0);
    session.print(&output)
}

fn regular_source(session: &mut Session, source: &str) -> Option<std::path::PathBuf> {
    let source = match session.drives.native(source) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&path_error(error));
            return None;
        }
    };
    let metadata = match fs::symlink_metadata(&source) {
        Ok(metadata) => metadata,
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            return None;
        }
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        session.fail(&PathError::NoSuchPath.to_string());
        return None;
    }
    Some(source)
}

pub(super) fn copy_one(
    session: &mut Session,
    source: &std::path::Path,
    target: &std::path::Path,
) -> bool {
    if let Ok(metadata) = fs::symlink_metadata(target) {
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            session.fail("The target cannot be replaced.");
            return false;
        }
    }
    let same_file = source
        .canonicalize()
        .ok()
        .zip(target.canonicalize().ok())
        .is_some_and(|(source, target)| source == target);
    if same_file {
        session.fail("The file cannot be copied onto itself.\n        0 file(s) copied.");
        return false;
    }
    if let Err(error) = fs::copy(source, target) {
        session.fail(&path_error(PathError::Io(error)));
        return false;
    }
    true
}

fn split_pattern(source: &str) -> Option<(&str, &str, String)> {
    let slash = source.rfind(['\\', '/']);
    let (directory, pattern) = match slash {
        Some(index) => (&source[..index], &source[index + 1..]),
        None => (".", source),
    };
    if pattern.is_empty() || !pattern.contains(['*', '?']) {
        return None;
    }
    let prefix = slash.map_or_else(String::new, |index| source[..=index].replace('/', "\\"));
    Some((
        if directory.is_empty() { "." } else { directory },
        pattern,
        prefix,
    ))
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        error => error.to_string(),
    }
}
