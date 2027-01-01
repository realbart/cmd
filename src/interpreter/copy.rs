//! The `COPY` command.

use super::r#for::wildcard_matches;
use super::{help, input, paths, session::Session};
use crate::drives::PathError;
use crate::text::fold;
use std::fs;
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";
const SUCCESS: &[u8] = b"        1 file(s) copied.\n";

pub(super) const HELP_TEXT: &[u8] =
    b"COPY [/A | /B] [/V] [/Y | /-Y] source[+source ...] [target]\n\
\n\
Copies one regular file or one source wildcard into an existing directory.\n\
\n\
  source  Regular file or one filename pattern containing * or ?.\n\
  target  Destination file, or existing directory receiving source names.\n\
  source  Regular file, + list, or one filename pattern containing * or ?.\n\
  /B      Select byte-for-byte binary copy.\n\
  /A      Stop reading at 0x1A and append 0x1A to the destination.\n\
  /Y      Permit overwrite without prompting in non-interactive use.\n\
  /-Y     Ask before replacing an existing regular target.\n\
  /V      Verify destination bytes against the intended output.\n\
\n\
Copy is byte-for-byte and replaces an existing regular target. Copying onto\n\
the source and replacing symlinks are refused.\n\
\n\
Other switch options, wildcard destinations, devices and interactive prompts\n\
are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"COPY");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let mut files = Vec::new();
    let mut text_mode = false;
    let mut mode_specified = false;
    let mut verify = false;
    let mut prompt_overwrite = false;
    for operand in operands {
        if operand.eq_ignore_ascii_case(b"/A") {
            text_mode = true;
            mode_specified = true;
            continue;
        }
        if operand.eq_ignore_ascii_case(b"/B") {
            text_mode = false;
            mode_specified = true;
            continue;
        }
        if operand.eq_ignore_ascii_case(b"/Y") {
            prompt_overwrite = false;
            continue;
        }
        if operand.eq_ignore_ascii_case(b"/-Y") {
            prompt_overwrite = true;
            continue;
        }
        if operand.eq_ignore_ascii_case(b"/V") {
            verify = true;
            continue;
        }
        if operand.starts_with(b"/") {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        }
        files.push(operand);
    }
    if files.is_empty() || files.len() > 2 {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    let combined = files[0]
        .split(|byte| *byte == b'+')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if combined.is_empty() {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    }
    if combined.len() > 1 && !mode_specified {
        text_mode = true;
    }
    if combined.len() > 1 {
        let target = if let Some(target) = files.get(1) {
            match paths::without_quotes(target) {
                Ok(target) => target,
                Err(error) => {
                    session.fail(&error.to_string());
                    return Ok(());
                }
            }
        } else {
            ".".to_owned()
        };
        return copy_combined(
            session,
            &combined,
            &target,
            text_mode,
            verify,
            prompt_overwrite,
        );
    }
    let source = match paths::without_quotes(&files[0]) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target = if let Some(target) = files.get(1) {
        match paths::without_quotes(target) {
            Ok(target) => target,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        }
    } else {
        ".".to_owned()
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
        return copy_pattern(
            session,
            &source,
            &target,
            text_mode,
            verify,
            prompt_overwrite,
        );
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
    if !copy_one(
        session,
        &source,
        &target,
        text_mode,
        verify,
        prompt_overwrite,
    ) {
        return Ok(());
    }
    session.set_status(0);
    session.print(SUCCESS)
}

fn copy_combined(
    session: &mut Session,
    sources: &[&[u8]],
    target: &str,
    text_mode: bool,
    verify: bool,
    prompt_overwrite: bool,
) -> io::Result<()> {
    let mut combined = Vec::new();
    for source in sources {
        let source = match paths::without_quotes(source) {
            Ok(source) => source,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        let native = match regular_source(session, &source) {
            Some(native) => native,
            None => return Ok(()),
        };
        let mut bytes = match fs::read(native) {
            Ok(bytes) => bytes,
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        };
        if text_mode {
            if let Some(end) = bytes.iter().position(|byte| *byte == 0x1A) {
                bytes.truncate(end);
            }
        }
        combined.extend(bytes);
    }
    if text_mode {
        combined.push(0x1A);
    }
    let mut target = match session.drives.native(target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if target.metadata().is_ok_and(|metadata| metadata.is_dir()) {
        let Some(first) = sources.first() else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        let first = match paths::without_quotes(first) {
            Ok(first) => first,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        let Some(name) = std::path::Path::new(&first).file_name() else {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        };
        target.push(name);
    }
    if !may_replace_target(session, &target, prompt_overwrite)? {
        return Ok(());
    }
    if let Err(error) = fs::write(&target, &combined) {
        session.fail(&path_error(PathError::Io(error)));
        return Ok(());
    }
    if verify {
        match fs::read(&target) {
            Ok(actual) if actual == combined => {}
            Ok(_) => {
                session.fail("Copy verification failed.");
                return Ok(());
            }
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return Ok(());
            }
        }
    }
    session.set_status(0);
    session.print(SUCCESS)
}

fn copy_pattern(
    session: &mut Session,
    source: &str,
    target: &std::path::Path,
    text_mode: bool,
    verify: bool,
    prompt_overwrite: bool,
) -> io::Result<()> {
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
        if !copy_one(
            session,
            source,
            &target,
            text_mode,
            verify,
            prompt_overwrite,
        ) {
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
    text_mode: bool,
    verify: bool,
    prompt_overwrite: bool,
) -> bool {
    let same_file = source
        .canonicalize()
        .ok()
        .zip(target.canonicalize().ok())
        .is_some_and(|(source, target)| source == target);
    if same_file {
        session.fail("The file cannot be copied onto itself.\n        0 file(s) copied.");
        return false;
    }
    match may_replace_target(session, target, prompt_overwrite) {
        Ok(true) => {}
        Ok(false) => {
            session.set_status(1);
            session.set_command_succeeded(false);
            return false;
        }
        Err(error) => {
            session.fail(&error.to_string());
            return false;
        }
    }
    let result = if text_mode {
        fs::read(source).and_then(|bytes| {
            let end = bytes
                .iter()
                .position(|byte| *byte == 0x1A)
                .unwrap_or(bytes.len());
            let mut output = bytes[..end].to_vec();
            output.push(0x1A);
            fs::write(target, &output).map(|_| output)
        })
    } else {
        fs::copy(source, target).map(|_| Vec::new())
    };
    let intended = match result {
        Ok(intended) => intended,
        Err(error) => {
            session.fail(&path_error(PathError::Io(error)));
            return false;
        }
    };
    if verify {
        let expected = if text_mode {
            intended
        } else {
            match fs::read(source) {
                Ok(bytes) => bytes,
                Err(error) => {
                    session.fail(&path_error(PathError::Io(error)));
                    return false;
                }
            }
        };
        match fs::read(target) {
            Ok(actual) if actual == expected => {}
            Ok(_) => {
                session.fail("Copy verification failed.");
                return false;
            }
            Err(error) => {
                session.fail(&path_error(PathError::Io(error)));
                return false;
            }
        }
    }
    true
}

fn may_replace_target(
    session: &mut Session,
    target: &std::path::Path,
    prompt_overwrite: bool,
) -> io::Result<bool> {
    let metadata = match fs::symlink_metadata(target) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        session.fail("The target cannot be replaced.");
        return Ok(false);
    }
    if !prompt_overwrite {
        return Ok(true);
    }
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    input::confirm(session, format!("Overwrite {name} (Y/N)? ").as_bytes())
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
