//! Executing `FOR` over literal, numeric, directory, recursive and file sets.

use super::execute::run_node;
use super::paths;
use super::session::Session;
use crate::command_line::{ForItems, ForTokens, Node};
use crate::platform;
use crate::text::fold;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) const HELP_TEXT: &[u8] = b"FOR %x IN (set) DO command\n\
FOR /D %x IN (pattern) DO command\n\
FOR /R root %x IN (pattern) DO command\n\
FOR /L %x IN (start,step,end) DO command\n\
FOR /F \"options\" %x IN (file) DO command\n\
\n\
Runs command for each selected entry and substitutes the case-sensitive loop\n\
variable %x; batch files use %%x. Literal sets split on blanks, commas and\n\
semicolons. Command may contain compound & sequences for every iteration.\n\
Wildcards * and ? in literal set items expand to mount-visible files and\n\
directories; a pattern with no matches runs no iteration.\n\
\n\
  %x        One-letter, case-sensitive replacement variable.\n\
  set       Literal items or the source selected by a mode below.\n\
  /D        Select only directories matching pattern.\n\
  /R root   Walk files below root and substitute full Windows paths.\n\
  /L        Count with start, step and end; positive or negative step allowed.\n\
  /F        Read tokens from lines of one file.\n\
  tokens=   Positive token indexes, ascending ranges, or * for the remainder.\n\
  delims=   Explicit delimiter bytes instead of blank and tab.\n\
  skip=     Number of physical lines to skip before tokenization.\n\
  eol=      One byte that makes a line a comment when it is the first byte.\n\
  usebackq  Swap quotes: backquotes run commands, single quotes are strings,\n\
            and double quotes permit one file name with spaces.\n\
\n\
Path modifiers in %~...x remove quotes and combine drive (d), path (p),\n\
name (n), extension (x), or full virtual path (f).\n\
\n\
Batch files use %%x for the loop variable. Grouped and nested bodies are\n\
supported. Unsupported behavior includes\n\
additional modifiers, string/backquote /F sources and /F options.\n";

pub fn run(session: &mut Session, variable: u8, items: &ForItems, body: &Node) -> io::Result<()> {
    session.set_status(0);
    session.set_command_succeeded(true);
    match items {
        ForItems::Literal(items) => {
            for item in items {
                if item.contains(&b'*') || item.contains(&b'?') {
                    for matched in matching_entries(session, item, false) {
                        run_for_iteration(session, body, variable, &matched)?;
                    }
                } else {
                    run_for_iteration(session, body, variable, item)?;
                }
            }
        }
        ForItems::Range { start, step, end } => {
            let mut value = *start;
            loop {
                let in_range = if *step > 0 {
                    value <= *end
                } else {
                    value >= *end
                };
                if !in_range {
                    break;
                }
                let item = value.to_string();
                run_for_iteration(session, body, variable, item.as_bytes())?;
                let Some(next) = value.checked_add(*step) else {
                    break;
                };
                value = next;
            }
        }
        ForItems::Directories(pattern) => {
            for item in matching_directories(session, pattern) {
                run_for_iteration(session, body, variable, &item)?;
            }
        }
        ForItems::Recursive { root, pattern } => {
            for item in matching_recursive_files(session, root, pattern) {
                run_for_iteration(session, body, variable, &item)?;
            }
        }
        ForItems::File {
            path,
            tokens,
            delimiters,
            skip,
            eol,
        } => {
            for values in tokenized_file(session, path, tokens, delimiters, *skip, *eol) {
                run_for_tokens(session, body, variable, &values)?;
            }
        }
        ForItems::Command {
            command,
            tokens,
            delimiters,
            skip,
            eol,
        } => {
            for values in tokenized_command(session, command, tokens, delimiters, *skip, *eol) {
                run_for_tokens(session, body, variable, &values)?;
            }
        }
        ForItems::String {
            text,
            tokens,
            delimiters,
            skip,
            eol,
        } => {
            for values in tokenized_bytes(text, tokens, delimiters, *skip, *eol) {
                run_for_tokens(session, body, variable, &values)?;
            }
        }
    }
    Ok(())
}

fn matching_directories(session: &mut Session, pattern: &[u8]) -> Vec<Vec<u8>> {
    matching_entries(session, pattern, true)
}

fn matching_entries(session: &mut Session, pattern: &[u8], directories_only: bool) -> Vec<Vec<u8>> {
    let Ok(pattern) = paths::without_quotes(pattern) else {
        session.fail("IF/FOR path contains non-UTF-8 bytes.");
        return Vec::new();
    };
    let slash = pattern.rfind(['\\', '/']);
    let (parent, name) = slash.map_or(("", pattern.as_str()), |index| {
        (&pattern[..index], &pattern[index + 1..])
    });
    let parent_shown = if parent.is_empty() { "." } else { parent };
    let entries = match session.entries(parent_shown) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    let prefix = slash.map_or_else(String::new, |index| pattern[..=index].to_owned());
    let mut matches = Vec::new();
    for entry in entries {
        if entry.hidden {
            continue;
        }
        if directories_only && !entry.file_type.is_dir() {
            continue;
        }
        if wildcard_matches(name, &entry.name) {
            matches.push(format!("{prefix}{}", entry.name).into_bytes());
        }
    }
    matches.sort_by_key(|path| fold(path));
    matches
}

fn matching_recursive_files(session: &mut Session, root: &[u8], pattern: &[u8]) -> Vec<Vec<u8>> {
    let (Ok(root), Ok(pattern)) = (paths::without_quotes(root), paths::without_quotes(pattern))
    else {
        session.fail("FOR /R path contains non-UTF-8 bytes.");
        return Vec::new();
    };
    let native = match session.drives.native(&root) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    let shown = match session.drives.shown(&root) {
        Ok(shown) => shown,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    let mut files = Vec::new();
    collect_recursive_files(
        session,
        &native,
        Path::new(""),
        &pattern,
        &mut files,
        &mut BTreeSet::new(),
    );
    files.sort_by_key(|relative| fold(relative.to_string_lossy().as_bytes()));
    files
        .into_iter()
        .map(|relative| {
            let relative = relative.to_string_lossy();
            format!("{shown}\\{relative}")
                .replace('/', "\\")
                .into_bytes()
        })
        .collect()
}

fn collect_recursive_files(
    session: &mut Session,
    directory: &Path,
    relative: &Path,
    pattern: &str,
    files: &mut Vec<PathBuf>,
    visited: &mut BTreeSet<PathBuf>,
) {
    let identity = match directory.canonicalize() {
        Ok(identity) => identity,
        Err(error) => {
            session.fail(&error.to_string());
            return;
        }
    };
    if !visited.insert(identity) {
        return;
    }
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error.to_string());
            return;
        }
    };
    let mut entries: Vec<_> = entries
        .filter_map(|entry| match entry {
            Ok(entry) => Some(entry),
            Err(error) => {
                session.fail(&error.to_string());
                None
            }
        })
        .collect();
    entries.sort_by_key(|entry| fold(&platform::into_bytes(entry.file_name())));
    for entry in entries {
        let child_relative = relative.join(entry.file_name());
        match entry.file_type() {
            Ok(kind) if kind.is_file() => {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if wildcard_matches(pattern, &name) {
                    files.push(child_relative);
                }
            }
            Ok(kind) if kind.is_dir() => {
                collect_recursive_files(
                    session,
                    &entry.path(),
                    &child_relative,
                    pattern,
                    files,
                    visited,
                );
            }
            Ok(_) => {}
            Err(error) => session.fail(&error.to_string()),
        }
    }
}

pub(crate) fn wildcard_matches(pattern: &str, name: &str) -> bool {
    let pattern = String::from_utf8(fold(pattern.as_bytes())).unwrap();
    let name = String::from_utf8(fold(name.as_bytes())).unwrap();
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    let mut matched = vec![false; name.len() + 1];
    matched[0] = true;
    for part in pattern {
        let mut next = vec![false; name.len() + 1];
        match part {
            '*' => {
                next[0] = matched[0];
                for index in 1..=name.len() {
                    next[index] = matched[index] || next[index - 1];
                }
            }
            '?' => {
                next[1..].copy_from_slice(&matched[..name.len()]);
            }
            literal => {
                for index in 1..=name.len() {
                    next[index] = matched[index - 1] && name[index - 1] == literal;
                }
            }
        }
        matched = next;
    }
    matched[name.len()]
}

fn tokenized_file(
    session: &mut Session,
    path: &[u8],
    tokens: &ForTokens,
    delimiters: &[u8],
    skip: usize,
    eol: u8,
) -> Vec<Vec<Vec<u8>>> {
    let Ok(path) = paths::without_quotes(path) else {
        session.fail("FOR /F path contains non-UTF-8 bytes.");
        return Vec::new();
    };
    let native = match session.drives.native(&path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    let bytes = match fs::read(native) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            session.fail(&format!("The system cannot find the file {path}."));
            session.set_status(2);
            session.set_command_succeeded(false);
            return Vec::new();
        }
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    tokenized_bytes(&bytes, tokens, delimiters, skip, eol)
}

fn tokenized_command(
    session: &mut Session,
    command: &[u8],
    tokens: &ForTokens,
    delimiters: &[u8],
    skip: usize,
    eol: u8,
) -> Vec<Vec<Vec<u8>>> {
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    let mut child = std::process::Command::new(executable);
    child
        .arg("-c")
        .arg(platform::to_os(command))
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit());
    if let Err(error) = session.apply_environment(&mut child) {
        session.fail(error);
        return Vec::new();
    }
    let output = match child.output() {
        Ok(output) => output,
        Err(error) => {
            session.fail(&error.to_string());
            return Vec::new();
        }
    };
    if !output.status.success() {
        session.set_status(output.status.code().unwrap_or(1));
        session.set_command_succeeded(false);
        return Vec::new();
    }
    tokenized_bytes(&output.stdout, tokens, delimiters, skip, eol)
}

fn tokenized_bytes(
    bytes: &[u8],
    tokens: &ForTokens,
    delimiters: &[u8],
    skip: usize,
    eol: u8,
) -> Vec<Vec<Vec<u8>>> {
    bytes
        .split(|&byte| byte == b'\n')
        .skip(skip)
        .filter_map(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.is_empty() || line.first() == Some(&eol) {
                return None;
            }
            let fields = split_for_fields(line, delimiters);
            match tokens {
                ForTokens::All => Some(vec![line
                    .iter()
                    .skip_while(|byte| delimiters.contains(byte))
                    .copied()
                    .collect()]),
                ForTokens::Indices(indices) => Some(
                    indices
                        .iter()
                        .map(|index| fields.get(index - 1).copied().unwrap_or_default().to_vec())
                        .collect(),
                ),
            }
        })
        .collect()
}

fn split_for_fields<'a>(line: &'a [u8], delimiters: &[u8]) -> Vec<&'a [u8]> {
    let mut fields = Vec::new();
    let mut rest = line;
    loop {
        while rest.first().is_some_and(|byte| delimiters.contains(byte)) {
            rest = &rest[1..];
        }
        if rest.is_empty() {
            return fields;
        }
        let end = rest
            .iter()
            .position(|byte| delimiters.contains(byte))
            .unwrap_or(rest.len());
        fields.push(&rest[..end]);
        rest = &rest[end..];
    }
}

fn run_for_tokens(
    session: &mut Session,
    body: &Node,
    variable: u8,
    values: &[Vec<u8>],
) -> io::Result<()> {
    let mut body = body.clone();
    for (offset, value) in values.iter().enumerate() {
        substitute_for_variable_in_node(session, &mut body, variable + offset as u8, value);
    }
    run_node(session, &body)
}

fn run_for_iteration(
    session: &mut Session,
    body: &Node,
    variable: u8,
    value: &[u8],
) -> io::Result<()> {
    let mut body = body.clone();
    substitute_for_variable_in_node(session, &mut body, variable, value);
    run_node(session, &body)
}

fn substitute_for_variable(session: &Session, text: &[u8], variable: u8, value: &[u8]) -> Vec<u8> {
    let marker = [b'%', variable];
    let mut output = Vec::new();
    let mut rest = text;
    while let Some(position) = rest.windows(2).position(|bytes| bytes == marker) {
        output.extend_from_slice(&rest[..position]);
        output.extend_from_slice(value);
        rest = &rest[position + marker.len()..];
    }
    output.extend_from_slice(rest);
    substitute_for_modified_variable(session, &output, variable, value)
}

fn substitute_for_modified_variable(
    session: &Session,
    text: &[u8],
    variable: u8,
    value: &[u8],
) -> Vec<u8> {
    let mut output = Vec::new();
    let mut rest = text;
    while let Some(position) = rest.windows(2).position(|bytes| bytes == b"%~") {
        output.extend_from_slice(&rest[..position]);
        let after = &rest[position + 2..];
        let Some(end) = after.iter().position(|byte| *byte == variable) else {
            output.extend_from_slice(b"%~");
            rest = after;
            continue;
        };
        let modifiers = &after[..end];
        output.extend_from_slice(
            &crate::expansion::path_modifiers::apply(&session.drives, value, modifiers, None)
                .unwrap_or_else(|_| value.to_vec()),
        );
        rest = &after[end + 1..];
    }
    output.extend_from_slice(rest);
    output
}

fn substitute_for_variable_in_node(session: &Session, node: &mut Node, variable: u8, value: &[u8]) {
    match node {
        Node::Command(command) => {
            command.text = substitute_for_variable(session, &command.text, variable, value);
            command.raw_text = substitute_for_variable(session, &command.raw_text, variable, value);
        }
        Node::Help(_) => {}
        Node::For { body, .. } => substitute_for_variable_in_node(session, body, variable, value),
        Node::If {
            when_true,
            when_false,
            ..
        } => {
            substitute_for_variable_in_node(session, when_true, variable, value);
            if let Some(when_false) = when_false {
                substitute_for_variable_in_node(session, when_false, variable, value);
            }
        }
        Node::Group { body, .. } => substitute_for_variable_in_node(session, body, variable, value),
        Node::Pipe(parts) | Node::And(parts) | Node::Or(parts) | Node::Sequence(parts) => {
            for part in parts {
                substitute_for_variable_in_node(session, part, variable, value);
            }
        }
    }
}
