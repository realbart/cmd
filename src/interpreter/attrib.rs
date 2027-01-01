//! The `ATTRIB` command's Linux hidden-attribute subset.

use super::r#for::wildcard_matches;
use super::{help, paths, session::Session};
use std::io;

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"ATTRIB [+H | -H] [drive:][path][name]\n\
\n\
Changes the product's effective hidden attribute on Linux.\n\
\n\
  With no +H/-H switch, displays H or a blank for selected entries.\n\
  +H  Hide the selected entry in product commands.\n\
  -H  Restore the Linux dot-name default or explicitly show it.\n\
\n\
One filename path or one * / ? pattern is supported. State is shared for the\n\
current boot and bound to filesystem entry identity.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"ATTRIB");
    }
    if argument.is_empty() {
        return show_attributes(session, "*");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    if let [target] = operands.as_slice() {
        let target = match paths::without_quotes(target) {
            Ok(target) => target,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        return show_attributes(session, &target);
    }
    let [change, target] = operands.as_slice() else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let hidden = if change.eq_ignore_ascii_case(b"+H") {
        true
    } else if change.eq_ignore_ascii_case(b"-H") {
        false
    } else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let target = match paths::without_quotes(target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    if target.contains(['*', '?']) {
        return set_pattern(session, &target, hidden);
    }
    match session.set_hidden_attribute(&target, hidden) {
        Ok(()) => {
            session.set_status(0);
            Ok(())
        }
        Err(error) => {
            session.fail(&error);
            Ok(())
        }
    }
}

fn show_attributes(session: &mut Session, source: &str) -> io::Result<()> {
    if source.contains(['*', '?']) {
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
        let mut output = Vec::new();
        for entry in entries {
            if wildcard_matches(pattern, &entry.name) {
                append_attribute_line(session, directory, &entry, &mut output);
            }
        }
        session.set_status(if output.is_empty() { 1 } else { 0 });
        session.print(&output)
    } else {
        let native = match session.drives.native(source) {
            Ok(native) => native,
            Err(error) => {
                session.fail(&error.to_string());
                return Ok(());
            }
        };
        let name = native
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let directory = source
            .rfind(['\\', '/'])
            .map_or(".", |index| &source[..index]);
        let entries = match session.entries(directory) {
            Ok(entries) => entries,
            Err(error) => {
                session.fail(&error);
                return Ok(());
            }
        };
        let Some(entry) = entries.into_iter().find(|entry| entry.name == name) else {
            session.fail("The system cannot find the path specified.");
            return Ok(());
        };
        let mut output = Vec::new();
        append_attribute_line(session, directory, &entry, &mut output);
        session.set_status(0);
        session.print(&output)
    }
}

fn append_attribute_line(
    session: &Session,
    directory: &str,
    entry: &crate::drives::DirectoryEntry,
    output: &mut Vec<u8>,
) {
    let path = if directory.ends_with('\\') {
        format!("{directory}{}", entry.name)
    } else {
        format!("{directory}\\{}", entry.name)
    };
    let shown = session.drives.shown(&path).unwrap_or(path);
    output.extend_from_slice(if entry.hidden { b"H  " } else { b"   " });
    output.extend_from_slice(shown.as_bytes());
    output.push(b'\n');
}

fn set_pattern(session: &mut Session, source: &str, hidden: bool) -> io::Result<()> {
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
        .filter(|entry| wildcard_matches(pattern, &entry.name))
        .collect::<Vec<_>>();
    matches.sort_by_key(|entry| crate::text::fold(entry.name.as_bytes()));
    if matches.is_empty() {
        session.fail("The system cannot find the path specified.");
        return Ok(());
    }
    for entry in matches {
        let path = if directory.ends_with('\\') {
            format!("{directory}{}", entry.name)
        } else {
            format!("{directory}\\{}", entry.name)
        };
        if let Err(error) = session.set_hidden_attribute(&path, hidden) {
            session.fail(&error);
            return Ok(());
        }
    }
    session.set_status(0);
    Ok(())
}
