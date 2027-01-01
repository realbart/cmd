//! DOSKEY history utility integrated with the interactive line editor.

use super::{help, session::Session};
use std::fs;
use std::io;

pub(super) const HELP_TEXT: &[u8] = b"DOSKEY /HISTORY\n\
DOSKEY /MACROS\n\
DOSKEY /MACROFILE=filename\n\
DOSKEY name=[text]\n\
\n\
Displays the bounded command history of the current interactive session.\n\
\n\
  /HISTORY  Print submitted commands in order, one per line.\n\
  /REINSTALL\n\
            Clear temporary and persistent command history.\n\
  /LISTSIZE=count\n\
            Keep between 1 and 10000 command-history entries.\n\
  /MACROS   Print macros as name=text, one per line.\n\
  /MACROFILE=filename\n\
            Load line-oriented macros from a virtual file.\n\
  name=text Define a macro; an empty text deletes it.\n\
\n\
Macros accept $1 through $9, $*, $T, $G, $L, $B and $$.\n\
Insertion and size-management options are not supported yet.\n";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"DOSKEY");
    }
    if argument.eq_ignore_ascii_case(b"/HISTORY") || argument.eq_ignore_ascii_case(b"/H") {
        let mut output = Vec::new();
        for line in session.doskey_lines() {
            output.extend_from_slice(&line);
            output.push(b'\n');
        }
        session.set_status(0);
        return session.print(&output);
    }
    if argument.eq_ignore_ascii_case(b"/REINSTALL") {
        if let Err(error) =
            session.clear_doskey_history(super::line_editor::empty_history_payload())
        {
            session.fail(&format!("Cannot clear persistent DOSKEY history: {error}"));
            return Ok(());
        }
        session.set_status(0);
        return Ok(());
    }
    if let Some(size) = strip_prefix_ignore_case(argument, b"/LISTSIZE=") {
        let Some(size) = std::str::from_utf8(size)
            .ok()
            .and_then(|text| text.parse::<usize>().ok())
            .filter(|size| (1..=super::line_editor::MAX_HISTORY_LIMIT).contains(size))
        else {
            session.fail("Invalid DOSKEY /LISTSIZE value.");
            return Ok(());
        };
        session.set_doskey_history_limit(size);
        if let Err(error) = session.update_doskey_history(|payload| {
            super::line_editor::resize_history_payload(payload, size)
        }) {
            session.fail(&format!("Cannot resize persistent DOSKEY history: {error}"));
            return Ok(());
        }
        session.set_status(0);
        return Ok(());
    }
    if argument.eq_ignore_ascii_case(b"/MACROS") || argument.eq_ignore_ascii_case(b"/M") {
        let mut output = Vec::new();
        for (name, text) in session.doskey_macros() {
            output.extend_from_slice(&name);
            output.push(b'=');
            output.extend_from_slice(&text);
            output.push(b'\n');
        }
        session.set_status(0);
        return session.print(&output);
    }
    if let Some(path) = strip_prefix_ignore_case(argument, b"/MACROFILE=") {
        return load_macro_file(session, path);
    }
    if let Some(equals) = argument.iter().position(|&byte| byte == b'=') {
        let name = argument[..equals].trim_ascii();
        if name.is_empty()
            || name
                .iter()
                .any(|byte| byte.is_ascii_whitespace() || *byte == b'/')
        {
            session.fail("The syntax of the command is incorrect.");
            return Ok(());
        }
        session.set_doskey_macro(name, argument[equals + 1..].trim_ascii_start());
        session.set_status(0);
        return Ok(());
    }
    session.fail("The syntax of the command is incorrect.");
    Ok(())
}

fn strip_prefix_ignore_case<'a>(text: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    let start = text.get(..prefix.len())?;
    start
        .eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

fn load_macro_file(session: &mut Session, argument: &[u8]) -> io::Result<()> {
    let path = match super::paths::without_quotes(argument) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let native = match session.drives.native(&path) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let bytes = match fs::read(native) {
        Ok(bytes) => bytes,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    for line in bytes.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let Some(equals) = line.iter().position(|&byte| byte == b'=') else {
            if !line.trim_ascii().is_empty() {
                session.fail("DOSKEY macro file contains an invalid line.");
                return Ok(());
            }
            continue;
        };
        let name = line[..equals].trim_ascii();
        if name.is_empty() || name.iter().any(|byte| byte.is_ascii_whitespace()) {
            session.fail("DOSKEY macro file contains an invalid name.");
            return Ok(());
        }
        session.set_doskey_macro(name, line[equals + 1..].trim_ascii_start());
    }
    session.set_status(0);
    Ok(())
}
