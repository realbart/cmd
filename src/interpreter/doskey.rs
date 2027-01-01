//! DOSKEY history utility integrated with the interactive line editor.

use super::session::Session;
use std::fs;
use std::io;

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return Ok(());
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
        session.clear_doskey_history();
        session.set_status(0);
        return Ok(());
    }
    if argument.eq_ignore_ascii_case(b"/INSERT") {
        session.set_doskey_insert_mode(true);
        session.set_status(0);
        return Ok(());
    }
    if argument.eq_ignore_ascii_case(b"/OVERSTRIKE") {
        session.set_doskey_insert_mode(false);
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
    if let Some(scope) = strip_prefix_ignore_case(argument, b"/MACROS:") {
        let macros = if scope.eq_ignore_ascii_case(b"ALL") {
            session.doskey_all_macros()
        } else {
            session.doskey_macros_for(scope)
        };
        let mut output = Vec::new();
        for (name, text) in macros {
            output.extend_from_slice(&name);
            output.push(b'=');
            output.extend_from_slice(&text);
            output.push(b'\n');
        }
        session.set_status(0);
        return session.print(&output);
    }
    if let Some(scope) = strip_prefix_ignore_case(argument, b"/EXENAME=") {
        let (scope, rest) = scope
            .iter()
            .position(|byte| byte.is_ascii_whitespace())
            .map_or((scope, &[][..]), |end| {
                (&scope[..end], scope[end..].trim_ascii_start())
            });
        if scope.is_empty()
            || scope
                .iter()
                .any(|byte| byte.is_ascii_whitespace() || *byte == b'=')
        {
            session.fail("The syntax of the command is incorrect.");
            return Ok(());
        }
        session.set_doskey_macro_scope(scope);
        if !rest.is_empty() {
            return run(session, rest);
        }
        session.set_status(0);
        return Ok(());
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
