//! Minimal DOSKEY-style interactive line editing.

use super::help::COMMAND_NAMES;
use super::prompt;
use super::reader::{self, Input};
use super::session::Session;
use crate::drives::DirectoryEntry;
use crate::text::fold;
use std::io::{self, Read, Write};

const HISTORY_FORMAT: &[u8; 4] = b"HST1";
const DEFAULT_HISTORY_LIMIT: usize = 1000;
pub(crate) const MAX_HISTORY_LIMIT: usize = 10000;

pub struct History {
    lines: Vec<Vec<u8>>,
    index: Option<usize>,
    draft: Vec<u8>,
    limit: usize,
}

impl Default for History {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            index: None,
            draft: Vec::new(),
            limit: DEFAULT_HISTORY_LIMIT,
        }
    }
}

impl History {
    pub fn load(session: &Session) -> Self {
        let mut history = Self::default();
        match session.read_doskey_history() {
            Ok(Some(payload)) => match decode_history(&payload) {
                Ok(lines) => history.lines = lines,
                Err(error) => warn_history(error),
            },
            Ok(None) => {}
            Err(error) => warn_history(error),
        }
        history.limit = session.doskey_history_limit();
        trim_history(&mut history.lines, history.limit);
        session.set_doskey_lines(history.lines.clone());
        history
    }

    fn remember(&mut self, session: &Session, line: &[u8]) {
        self.lines.push(line.to_vec());
        trim_history(&mut self.lines, self.limit);
        session.set_doskey_lines(self.lines.clone());
        if let Err(error) = session.update_doskey_history(|payload| {
            let mut lines = match payload {
                Some(payload) => decode_history(payload)?,
                None => Vec::new(),
            };
            lines.push(line.to_vec());
            trim_history(&mut lines, self.limit);
            Ok(encode_history(&lines))
        }) {
            warn_history(error);
        }
    }
}

pub fn read_line(
    session: &Session,
    input: &mut impl Read,
    history: &mut History,
) -> io::Result<Input> {
    let input_line = match reader::read_line(input)? {
        Input::Line(line) => line,
        other => return Ok(other),
    };
    let mut line = Vec::new();
    let mut cursor = 0;
    history.lines = session.doskey_lines();
    history.limit = session.doskey_history_limit();
    history.index = None;
    history.draft.clear();
    let mut rest = input_line.as_slice();
    while let Some((&byte, tail)) = rest.split_first() {
        match byte {
            b'\r' => rest = tail,
            0x1b if tail.starts_with(b"[A") => {
                recall_previous(session, history, &mut line)?;
                cursor = line.len();
                rest = &tail[2..];
            }
            0x1b if tail.starts_with(b"[B") => {
                recall_next(session, history, &mut line)?;
                cursor = line.len();
                rest = &tail[2..];
            }
            0x1b if tail.starts_with(b"[5~") => {
                recall_edge(session, history, &mut line, false)?;
                cursor = line.len();
                rest = &tail[3..];
            }
            0x1b if tail.starts_with(b"[6~") => {
                recall_edge(session, history, &mut line, true)?;
                cursor = line.len();
                rest = &tail[3..];
            }
            0x1b if tail.starts_with(b"[D") => {
                cursor = cursor.saturating_sub(1);
                rest = &tail[2..];
            }
            0x1b if tail.starts_with(b"[C") => {
                cursor = (cursor + 1).min(line.len());
                rest = &tail[2..];
            }
            0x1b if tail.starts_with(b"[H") || tail.starts_with(b"[1~") => {
                cursor = 0;
                rest = &tail[2..];
            }
            0x1b if tail.starts_with(b"[F") || tail.starts_with(b"[4~") => {
                cursor = line.len();
                rest = &tail[2..];
            }
            b'\t' => {
                complete(session, &mut line)?;
                cursor = line.len();
                rest = tail;
            }
            byte => {
                line.insert(cursor, byte);
                cursor += 1;
                rest = tail;
            }
        }
    }
    if !line.is_empty() {
        history.remember(session, &line);
    }
    Ok(Input::Line(line))
}

fn complete(session: &Session, line: &mut Vec<u8>) -> io::Result<()> {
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
    let Some(first) = candidates.first() else {
        return Ok(());
    };
    let common = common_prefix(&candidates);
    if common.len() < token.len() {
        return Ok(());
    }
    line.truncate(start);
    line.extend_from_slice(&common);
    if candidates.len() == 1 && common.len() == first.name.len() {
        line.extend_from_slice(&first.suffix);
    }
    redraw(session, line)
}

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
    let Ok(entries) = session.drives.entries(directory) else {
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
    let separator = if directory { b'\\' } else { b' ' };
    let mut suffix = vec![separator];
    if needs_quotes {
        suffix.insert(0, b'"');
    }
    Candidate { name, suffix }
}

fn starts_ascii_case_insensitive(candidate: &[u8], prefix: &[u8]) -> bool {
    candidate.len() >= prefix.len() && candidate[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn common_prefix(candidates: &[Candidate]) -> Vec<u8> {
    let first = &candidates[0].name;
    let mut length = first.len();
    for candidate in &candidates[1..] {
        length = length.min(candidate.name.len());
        while !first[..length].eq_ignore_ascii_case(&candidate.name[..length]) {
            length -= 1;
        }
    }
    first[..length].to_vec()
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

fn redraw(session: &Session, line: &[u8]) -> io::Result<()> {
    let mut displayed = b"\r\x1b[2K".to_vec();
    displayed.extend_from_slice(&prompt::render(session));
    displayed.extend_from_slice(line);
    session.print(&displayed)
}

fn encode_history(lines: &[Vec<u8>]) -> Vec<u8> {
    let mut output = HISTORY_FORMAT.to_vec();
    output.extend_from_slice(&(lines.len() as u64).to_le_bytes());
    for line in lines {
        output.extend_from_slice(&(line.len() as u64).to_le_bytes());
        output.extend_from_slice(line);
    }

    output
}

pub(crate) fn empty_history_payload() -> Vec<u8> {
    encode_history(&[])
}

fn decode_history(mut payload: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    if !payload.starts_with(HISTORY_FORMAT) {
        return Err("DOSKEY history has an unknown format".into());
    }
    payload = &payload[HISTORY_FORMAT.len()..];
    let count = take_u64(&mut payload)
        .ok_or_else(|| "DOSKEY history is truncated".to_owned())?
        .try_into()
        .map_err(|_| "DOSKEY history entry count is invalid".to_owned())?;
    if count > MAX_HISTORY_LIMIT {
        return Err("DOSKEY history contains too many entries".into());
    }
    let mut lines = Vec::with_capacity(count);
    for _ in 0..count {
        let length: usize = take_u64(&mut payload)
            .ok_or_else(|| "DOSKEY history is truncated".to_owned())?
            .try_into()
            .map_err(|_| "DOSKEY history entry length is invalid".to_owned())?;
        if length > payload.len() {
            return Err("DOSKEY history is truncated".into());
        }
        lines.push(payload[..length].to_vec());
        payload = &payload[length..];
    }
    if !payload.is_empty() {
        return Err("DOSKEY history has trailing data".into());
    }
    Ok(lines)
}

fn take_u64(payload: &mut &[u8]) -> Option<u64> {
    let bytes: [u8; 8] = payload.get(..8)?.try_into().ok()?;
    *payload = &payload[8..];
    Some(u64::from_le_bytes(bytes))
}

fn trim_history(lines: &mut Vec<Vec<u8>>, limit: usize) {
    if lines.len() > limit {
        lines.drain(..lines.len() - limit);
    }
}

pub(crate) fn resize_history_payload(
    payload: Option<&[u8]>,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let mut lines = match payload {
        Some(payload) => decode_history(payload)?,
        None => Vec::new(),
    };
    trim_history(&mut lines, limit);
    Ok(encode_history(&lines))
}

fn warn_history(error: impl std::fmt::Display) {
    let _ = writeln!(
        io::stderr(),
        "DOSKEY history is unavailable; using in-memory history only: {error}"
    );
}
