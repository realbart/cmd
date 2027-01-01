//! Minimal DOSKEY-style interactive line editing.

use super::help::COMMAND_NAMES;
use super::prompt;
use super::reader::Input;
use super::session::Session;
use crate::drives::DirectoryEntry;
use crate::platform;
use crate::text::fold;
use std::io::{self, Read};

const DEFAULT_HISTORY_LIMIT: usize = 1000;
pub(crate) const MAX_HISTORY_LIMIT: usize = 10000;

pub struct History {
    lines: Vec<Vec<u8>>,
    index: Option<usize>,
    draft: Vec<u8>,
    limit: usize,
    completion: Option<Completion>,
    history_menu: bool,
    history_menu_rows: usize,
}

impl Default for History {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            index: None,
            draft: Vec::new(),
            limit: DEFAULT_HISTORY_LIMIT,
            completion: None,
            history_menu: false,
            history_menu_rows: 0,
        }
    }
}

impl History {
    pub fn load(session: &Session) -> Self {
        let history = Self {
            limit: session.doskey_history_limit(),
            ..Self::default()
        };
        session.set_doskey_lines(history.lines.clone());
        history
    }

    fn remember(&mut self, session: &Session, line: &[u8]) {
        self.lines.push(line.to_vec());
        trim_history(&mut self.lines, self.limit);
        session.set_doskey_lines(self.lines.clone());
    }
}

pub fn read_line(
    session: &Session,
    input: &mut impl Read,
    history: &mut History,
) -> io::Result<Input> {
    let _editing = platform::LineEditingGuard::enter()?;
    let mut line = Vec::new();
    let mut cursor = 0;
    history.lines = session.doskey_lines();
    history.limit = session.doskey_history_limit();
    history.index = None;
    history.draft.clear();
    history.completion = None;
    history.history_menu = false;
    history.history_menu_rows = 0;
    loop {
        let byte = match read_byte(input) {
            Ok(Some(byte)) => byte,
            Ok(None) => {
                return if line.is_empty() {
                    Ok(Input::End)
                } else {
                    Ok(Input::Line(line))
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                return Ok(Input::Interrupted);
            }
            Err(error) => return Err(error),
        };
        match byte {
            b'\r' | b'\n' => {
                if history.history_menu {
                    clear_history_menu(session, history, &line)?;
                }
                history.history_menu = false;
                session.print(b"\r\n")?;
                if !line.is_empty() {
                    history.remember(session, &line);
                }
                return Ok(Input::Line(line));
            }
            0x04 => {
                session.print(b"\r\n")?;
                return Ok(Input::End);
            }
            0x7f | 0x08 => {
                history.completion = None;
                if cursor > 0 {
                    cursor -= 1;
                    line.remove(cursor);
                    redraw_at(session, &line, cursor)?;
                }
            }
            0x1b => {
                history.completion = None;
                let Some(second) = read_escape_start(input)? else {
                    line.clear();
                    cursor = 0;
                    redraw_at(session, &line, cursor)?;
                    continue;
                };
                if second == b'O' {
                    match read_sequence_byte(input)? {
                        Some(b'P') => copy_one_template(
                            history,
                            &mut line,
                            &mut cursor,
                            session.doskey_insert_mode(),
                        ),
                        Some(b'Q') => {
                            copy_template(session, input, history, &mut line, &mut cursor)?
                        }
                        Some(b'R') => copy_template_remainder(history, &mut line, &mut cursor),
                        Some(b'S') => delete_template_to(session, input, &mut line, &mut cursor)?,
                        _ => {}
                    }
                    redraw_at(session, &line, cursor)?;
                    continue;
                }
                if second != b'[' {
                    continue;
                }
                let (final_byte, parameters) = read_control_sequence(input)?;
                match final_byte {
                    b'A' => {
                        recall_previous(session, history, &mut line)?;
                        cursor = line.len();
                        if history.history_menu {
                            render_history_menu(session, history)?;
                        }
                    }
                    b'B' => {
                        recall_next(session, history, &mut line)?;
                        cursor = line.len();
                        if history.history_menu {
                            render_history_menu(session, history)?;
                        }
                    }
                    b'C' if parameters == b"1;5" => cursor = word_right(&line, cursor),
                    b'D' if parameters == b"1;5" => cursor = word_left(&line, cursor),
                    b'C' => {
                        copy_one_template(
                            history,
                            &mut line,
                            &mut cursor,
                            session.doskey_insert_mode(),
                        );
                    }
                    b'D' => cursor = cursor.saturating_sub(1),
                    b'H' => cursor = 0,
                    b'F' => cursor = line.len(),
                    b'~' => match parameters.as_slice() {
                        b"1" => cursor = 0,
                        b"4" => cursor = line.len(),
                        b"5" => {
                            recall_edge(session, history, &mut line, false)?;
                            cursor = line.len();
                        }
                        b"6" => {
                            recall_edge(session, history, &mut line, true)?;
                            cursor = line.len();
                        }
                        b"12" => copy_template(session, input, history, &mut line, &mut cursor)?,
                        b"15" => copy_whole_template(history, &mut line, &mut cursor),
                        b"17" => {
                            insert_byte(0x1A, &mut line, &mut cursor, session.doskey_insert_mode())
                        }
                        b"18" => select_history(session, history, &mut line, &mut cursor)?,
                        b"19" => search_history(session, history, &mut line, &mut cursor)?,
                        b"20" => {
                            select_history_number(session, input, history, &mut line, &mut cursor)?
                        }
                        b"20;3" => clear_history(session, history)?,
                        b"21;3" => session.clear_doskey_macros(),
                        _ => {}
                    },
                    _ => {}
                }
                redraw_at(session, &line, cursor)?;
            }
            b'\t' => {
                complete(session, &mut line, history)?;
                cursor = line.len();
            }
            byte => {
                history.completion = None;
                insert_byte(byte, &mut line, &mut cursor, session.doskey_insert_mode());
                redraw_at(session, &line, cursor)?;
            }
        }
    }
}

fn read_byte(input: &mut impl Read) -> io::Result<Option<u8>> {
    let mut byte = [0];
    match input.read(&mut byte) {
        Ok(0) => Ok(None),
        Ok(_) => Ok(Some(byte[0])),
        Err(error) => Err(error),
    }
}

fn read_sequence_byte(input: &mut impl Read) -> io::Result<Option<u8>> {
    read_byte(input)
}

fn read_escape_start(input: &mut impl Read) -> io::Result<Option<u8>> {
    let mut descriptor = libc::pollfd {
        fd: libc::STDIN_FILENO,
        events: libc::POLLIN,
        revents: 0,
    };
    let ready = unsafe { libc::poll(&mut descriptor, 1, 25) };
    if ready == 0 {
        return Ok(None);
    }
    if ready < 0 {
        return Err(io::Error::last_os_error());
    }
    read_byte(input)
}

fn read_control_sequence(input: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut parameters = Vec::new();
    loop {
        let Some(byte) = read_sequence_byte(input)? else {
            return Ok((0, parameters));
        };
        if (0x40..=0x7e).contains(&byte) {
            return Ok((byte, parameters));
        }
        parameters.push(byte);
    }
}

fn insert_byte(byte: u8, line: &mut Vec<u8>, cursor: &mut usize, insert: bool) {
    if insert || *cursor >= line.len() {
        line.insert(*cursor, byte);
    } else {
        line[*cursor] = byte;
    }
    *cursor += 1;
}

fn word_left(line: &[u8], cursor: usize) -> usize {
    let mut cursor = cursor.saturating_sub(1);
    while cursor > 0 && line[cursor].is_ascii_whitespace() {
        cursor -= 1;
    }
    while cursor > 0 && !line[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    cursor
}

fn word_right(line: &[u8], cursor: usize) -> usize {
    let mut cursor = cursor;
    while cursor < line.len() && !line[cursor].is_ascii_whitespace() {
        cursor += 1;
    }
    while cursor < line.len() && line[cursor].is_ascii_whitespace() {
        cursor += 1;
    }
    cursor
}

#[derive(Clone)]
struct Completion {
    start: usize,
    candidates: Vec<Candidate>,
    index: usize,
}

fn complete(session: &Session, line: &mut Vec<u8>, history: &mut History) -> io::Result<()> {
    if let Some(completion) = &mut history.completion {
        completion.index = (completion.index + 1) % completion.candidates.len();
        replace_completion(line, completion);
        return redraw(session, line);
    }
    let start = line
        .iter()
        .rposition(|byte| byte.is_ascii_whitespace())
        .map_or(0, |index| index + 1);
    let token = &line[start..];
    let command_position = !line[..start].iter().any(|byte| !byte.is_ascii_whitespace());
    let mut candidates = Vec::new();
    if command_position {
        candidates.extend(
            COMMAND_NAMES
                .iter()
                .filter(|name| starts_ascii_case_insensitive(name, token))
                .map(|name| Candidate {
                    name: name.to_vec(),
                    suffix: b" ".to_vec(),
                }),
        );
    }
    candidates.extend(file_candidates(session, token));
    candidates.sort_by_key(|candidate| fold(&candidate.name));
    candidates.dedup_by(|a, b| fold(&a.name) == fold(&b.name));
    if candidates.is_empty() {
        return Ok(());
    }
    let completion = Completion {
        start,
        candidates,
        index: 0,
    };
    replace_completion(line, &completion);
    history.completion = Some(completion);
    redraw(session, line)
}

fn replace_completion(line: &mut Vec<u8>, completion: &Completion) {
    let candidate = &completion.candidates[completion.index];
    line.truncate(completion.start);
    line.extend_from_slice(&candidate.name);
    line.extend_from_slice(&candidate.suffix);
}

#[derive(Clone)]
struct Candidate {
    name: Vec<u8>,
    suffix: Vec<u8>,
}

fn file_candidates(session: &Session, token: &[u8]) -> Vec<Candidate> {
    let quoted = token.starts_with(b"\"");
    let token = token.strip_prefix(b"\"").unwrap_or(token);
    let text = String::from_utf8_lossy(token);
    let separator = text.rfind(['\\', '/']);
    let (directory, prefix, name) = match separator {
        Some(index) => (&text[..index], &text[..=index], &text[index + 1..]),
        None => (".", "", text.as_ref()),
    };
    let Ok(entries) = session.entries(directory) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|entry| starts_ascii_case_insensitive(entry.name.as_bytes(), name.as_bytes()))
        .map(|entry| file_candidate(prefix, entry, quoted))
        .collect()
}

fn file_candidate(prefix: &str, entry: &DirectoryEntry, quoted: bool) -> Candidate {
    let mut name = prefix.as_bytes().to_vec();
    name.extend_from_slice(entry.name.as_bytes());
    let needs_quotes = quoted || name.iter().any(|byte| byte.is_ascii_whitespace());
    if needs_quotes {
        name.insert(0, b'"');
    }
    let directory = entry.file_type.is_dir()
        || entry.file_type.is_symlink()
            && std::fs::metadata(&entry.path).is_ok_and(|metadata| metadata.is_dir());
    let mut suffix = if directory { Vec::new() } else { vec![b' '] };
    if needs_quotes {
        suffix.insert(0, b'"');
    }
    Candidate { name, suffix }
}

fn starts_ascii_case_insensitive(candidate: &[u8], prefix: &[u8]) -> bool {
    candidate.len() >= prefix.len() && candidate[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn recall_previous(session: &Session, history: &mut History, line: &mut Vec<u8>) -> io::Result<()> {
    let Some(index) = (match history.index {
        Some(index) => index.checked_sub(1),
        None => {
            history.draft = line.clone();
            history.lines.len().checked_sub(1)
        }
    }) else {
        return Ok(());
    };
    history.index = Some(index);
    *line = history.lines[index].clone();
    redraw(session, line)
}

fn recall_next(session: &Session, history: &mut History, line: &mut Vec<u8>) -> io::Result<()> {
    let Some(index) = history.index else {
        return Ok(());
    };
    if let Some(next) = index
        .checked_add(1)
        .filter(|next| *next < history.lines.len())
    {
        history.index = Some(next);
        *line = history.lines[next].clone();
    } else {
        history.index = None;
        *line = std::mem::take(&mut history.draft);
    }
    redraw(session, line)
}

fn recall_edge(
    session: &Session,
    history: &mut History,
    line: &mut Vec<u8>,
    latest: bool,
) -> io::Result<()> {
    if history.lines.is_empty() {
        return Ok(());
    }
    if history.index.is_none() {
        history.draft = line.clone();
    }
    let index = if latest { history.lines.len() - 1 } else { 0 };
    history.index = Some(index);
    *line = history.lines[index].clone();
    redraw(session, line)
}

fn select_history(
    session: &Session,
    history: &mut History,
    line: &mut Vec<u8>,
    cursor: &mut usize,
) -> io::Result<()> {
    if history.lines.is_empty() {
        return Ok(());
    }
    history.draft = line.clone();
    let selected = history.lines.len() - 1;
    history.index = Some(selected);
    *line = history.lines[selected].clone();
    *cursor = line.len();
    history.history_menu = true;
    render_history_menu(session, history)?;
    history.history_menu_rows = history.lines.len();
    Ok(())
}

fn render_history_menu(session: &Session, history: &History) -> io::Result<()> {
    if history.history_menu_rows != 0 {
        session.print(format!("\x1b[{}A\r\x1b[J", history.history_menu_rows + 1).as_bytes())?;
    }
    session.print(b"\r\n")?;
    for (index, entry) in history.lines.iter().enumerate() {
        if history.index == Some(index) {
            session.print(b"\x1b[35;47m")?;
            session.print(format!(" \u{25b8}{index:>2}: ").as_bytes())?;
            session.print(entry)?;
            session.print(b"\x1b[0m")?;
        } else {
            session.print(format!("  {index:>2}: ").as_bytes())?;
            session.print(entry)?;
        }
        session.print(b"\r\n")?;
    }
    Ok(())
}

fn clear_history_menu(session: &Session, history: &History, selected: &[u8]) -> io::Result<()> {
    if history.history_menu_rows == 0 {
        return Ok(());
    }
    session.print(format!("\x1b[{}A\r\x1b[J", history.history_menu_rows + 1).as_bytes())?;
    redraw(session, selected)
}

fn template(history: &History) -> Option<&[u8]> {
    history
        .index
        .and_then(|index| history.lines.get(index))
        .or_else(|| history.lines.last())
        .map(Vec::as_slice)
}

fn copy_template(
    session: &Session,
    input: &mut impl Read,
    history: &History,
    line: &mut Vec<u8>,
    cursor: &mut usize,
) -> io::Result<()> {
    let Some(template) = template(history) else {
        return Ok(());
    };
    session.print(b"\r\nEnter char to copy up to: ")?;
    let Some(character) = read_sequence_byte(input)? else {
        return Ok(());
    };
    let start = (*cursor).min(template.len());
    let end = template[start..]
        .iter()
        .position(|&byte| byte == character)
        .map_or(template.len(), |offset| start + offset);
    line.splice(*cursor..*cursor, template[start..end].iter().copied());
    *cursor += end - start;
    Ok(())
}

fn copy_one_template(history: &History, line: &mut Vec<u8>, cursor: &mut usize, insert: bool) {
    if *cursor < line.len() {
        *cursor += 1;
        return;
    }
    if let Some(template) = template(history) {
        if let Some(&byte) = template.get(*cursor) {
            insert_byte(byte, line, cursor, insert);
        }
    }
}

fn copy_template_remainder(history: &History, line: &mut Vec<u8>, cursor: &mut usize) {
    let Some(template) = template(history) else {
        return;
    };
    let start = (*cursor).min(template.len());
    line.truncate(*cursor);
    line.extend_from_slice(&template[start..]);
    *cursor = line.len();
}

fn copy_whole_template(history: &History, line: &mut Vec<u8>, cursor: &mut usize) {
    let Some(template) = template(history) else {
        return;
    };
    line.clear();
    line.extend_from_slice(template);
    *cursor = line.len();
}

fn delete_template_to(
    session: &Session,
    input: &mut impl Read,
    line: &mut Vec<u8>,
    cursor: &mut usize,
) -> io::Result<()> {
    session.print(b"\r\nEnter char to delete up to: ")?;
    let Some(character) = read_sequence_byte(input)? else {
        return Ok(());
    };
    let Some(length) = line[*cursor..].iter().position(|&byte| byte == character) else {
        return Ok(());
    };
    line.drain(*cursor..*cursor + length);
    Ok(())
}

fn search_history(
    session: &Session,
    history: &mut History,
    line: &mut Vec<u8>,
    cursor: &mut usize,
) -> io::Result<()> {
    if history.index.is_none() {
        history.draft = line.clone();
    }
    let prefix = history.draft.clone();
    let start = history.index.unwrap_or(history.lines.len());
    if let Some(index) = (0..start)
        .rev()
        .find(|&index| history.lines[index].starts_with(&prefix))
    {
        history.index = Some(index);
        *line = history.lines[index].clone();
        *cursor = line.len();
        redraw_at(session, line, *cursor)?;
    }
    Ok(())
}

fn select_history_number(
    session: &Session,
    input: &mut impl Read,
    history: &mut History,
    line: &mut Vec<u8>,
    cursor: &mut usize,
) -> io::Result<()> {
    session.print(b"\r\nEnter history number: ")?;
    let mut number = Vec::new();
    loop {
        match read_sequence_byte(input)? {
            Some(b'\r') | Some(b'\n') => break,
            Some(byte @ b'0'..=b'9') => {
                number.push(byte);
                session.print(&[byte])?;
            }
            None => return Ok(()),
            _ => {}
        }
    }
    let Some(index) = std::str::from_utf8(&number)
        .ok()
        .and_then(|text| text.parse::<usize>().ok())
    else {
        return Ok(());
    };
    if let Some(entry) = history.lines.get(index) {
        history.index = Some(index);
        *line = entry.clone();
        *cursor = line.len();
    }
    Ok(())
}

fn clear_history(session: &Session, history: &mut History) -> io::Result<()> {
    history.lines.clear();
    history.index = None;
    history.draft.clear();
    session.clear_doskey_history();
    session.print(b"\r\nHistory cleared.\r\n")?;
    Ok(())
}

fn redraw(session: &Session, line: &[u8]) -> io::Result<()> {
    let mut displayed = b"\r\x1b[2K".to_vec();
    if session.echo {
        displayed.extend_from_slice(&prompt::render(session));
    }
    displayed.extend_from_slice(line);
    session.print(&displayed)
}

fn redraw_at(session: &Session, line: &[u8], cursor: usize) -> io::Result<()> {
    redraw(session, line)?;
    let remaining = line.len().saturating_sub(cursor);
    if remaining > 0 {
        session.print(format!("\x1b[{remaining}D").as_bytes())?;
    }
    Ok(())
}

fn trim_history(lines: &mut Vec<Vec<u8>>, limit: usize) {
    if lines.len() > limit {
        lines.drain(..lines.len() - limit);
    }
}
