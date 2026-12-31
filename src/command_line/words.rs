//! Reading single commands and redirections: quotes, carets and `rem`.

use super::cursor::{is_delimiter, Cursor};
use super::{Command, ParseError, Redirection, RedirectionKind, Target};

const REMARK: &[u8] = b"rem";

/// Reads one command up to an operator or the end of the line.
/// Within a group an unquoted `)` ends the command too.
pub fn command(cursor: &mut Cursor, in_group: bool) -> Result<Command, ParseError> {
    let mut text = Vec::new();
    let mut raw_text = Vec::new();
    let mut redirections = Vec::new();
    let mut quoted = false;
    while let Some(byte) = cursor.peek() {
        if byte == b'\n' {
            break;
        }
        if !quoted {
            if byte == b'&' || byte == b'|' || (byte == b')' && in_group) {
                break;
            }
            if let Some(redirection) = redirection(cursor, in_group)? {
                redirections.push(redirection);
                continue;
            }
            if text.is_empty() && is_delimiter(byte) {
                cursor.advance(1);
                continue;
            }
            // `@` only switches the echo off, so `@rem` is a remark as well.
            if text.iter().all(|&byte| byte == b'@') && starts_remark(cursor.rest()) {
                let remark = remark(cursor);
                text.extend_from_slice(&remark);
                raw_text.extend(remark);
                break;
            }
        }
        let before = cursor.rest();
        take(cursor, &mut text, &mut quoted)?;
        raw_text.extend_from_slice(&before[..before.len() - cursor.rest().len()]);
    }
    Ok(Command { text, raw_text, redirections })
}

/// Reads the redirection at the cursor, if one starts there.
pub fn redirection(cursor: &mut Cursor, in_group: bool) -> Result<Option<Redirection>, ParseError> {
    let Some(handle) = explicit_handle(cursor) else {
        return Ok(None);
    };
    let (kind, default_handle) = if cursor.eat(b">>") {
        (RedirectionKind::Append, 1)
    } else if cursor.eat(b">") {
        (RedirectionKind::Output, 1)
    } else if cursor.eat(b"<") {
        (RedirectionKind::Input, 0)
    } else {
        return Ok(None);
    };
    let target = if cursor.eat(b"&") {
        match cursor.next() {
            Some(digit @ b'0'..=b'9') => Target::Handle(digit - b'0'),
            _ => return Err(ParseError::MissingTarget),
        }
    } else {
        Target::File(file_name(cursor, in_group)?)
    };
    Ok(Some(Redirection { handle: handle.unwrap_or(default_handle), kind, target }))
}

/// Consumes the digit of `2>`. Returns `None` if no redirection starts here,
/// and `Some(None)` for a redirection without a digit.
fn explicit_handle(cursor: &mut Cursor) -> Option<Option<u8>> {
    let is_operator = |byte: Option<u8>| matches!(byte, Some(b'<' | b'>'));
    if is_operator(cursor.peek()) {
        return Some(None);
    }
    let digit = cursor.peek().filter(u8::is_ascii_digit)?;
    // A digit that ends a word, as in `a2>x`, belongs to that word.
    let stands_alone = cursor
        .previous()
        .is_none_or(|byte| is_delimiter(byte) || b"\n&|()".contains(&byte));
    if !stands_alone || !is_operator(cursor.peek_second()) {
        return None;
    }
    cursor.advance(1);
    Some(Some(digit - b'0'))
}

fn file_name(cursor: &mut Cursor, in_group: bool) -> Result<Vec<u8>, ParseError> {
    cursor.skip_delimiters();
    let mut name = Vec::new();
    let mut quoted = false;
    while let Some(byte) = cursor.peek() {
        let ends_name = byte == b'\n'
            || !quoted
                && (is_delimiter(byte) || b"&|<>".contains(&byte) || byte == b')' && in_group);
        if ends_name {
            break;
        }
        take(cursor, &mut name, &mut quoted)?;
    }
    if name.is_empty() {
        return Err(ParseError::MissingTarget);
    }
    Ok(name)
}

/// Moves the next character into `word`, applying quotes and carets.
fn take(cursor: &mut Cursor, word: &mut Vec<u8>, quoted: &mut bool) -> Result<(), ParseError> {
    let Some(mut byte) = cursor.next() else {
        return Ok(());
    };
    if byte == b'"' {
        *quoted = !*quoted;
    } else if byte == b'^' && !*quoted {
        byte = cursor.next().ok_or(ParseError::Incomplete)?;
        // A caret before a newline joins the lines; the character after it is literal.
        if byte == b'\n' {
            byte = cursor.next().ok_or(ParseError::Incomplete)?;
        }
    }
    word.push(byte);
    Ok(())
}

fn starts_remark(rest: &[u8]) -> bool {
    let is_word = rest
        .get(..REMARK.len())
        .is_some_and(|word| word.eq_ignore_ascii_case(REMARK));
    is_word
        && rest
            .get(REMARK.len())
            .is_none_or(|&byte| is_delimiter(byte) || byte == b'\n' || byte == b'&')
}

/// Everything after `rem` is comment text, operators and carets included.
fn remark(cursor: &mut Cursor) -> Vec<u8> {
    let rest = cursor.rest();
    let length = rest.iter().position(|&byte| byte == b'\n').unwrap_or(rest.len());
    cursor.advance(length);
    rest[..length].to_vec()
}
