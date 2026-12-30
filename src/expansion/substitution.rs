//! Substrings (`%name:~start,length%`) and replacements (`%name:old=new%`),
//! which delayed expansion writes with `!` instead of `%`.

use crate::text::{characters, fold};

/// Applies the modifier that follows `name:`. Returns the result and the text
/// after the closing `terminator`, or `None` if this is not a complete modifier.
pub(super) fn apply<'a>(
    value: &[u8],
    text: &'a [u8],
    terminator: u8,
) -> Option<(Vec<u8>, &'a [u8])> {
    let position = |from: usize, wanted: u8| {
        let found = text[from..].iter().position(|&byte| byte == wanted)?;
        Some(from + found)
    };
    if let Some(range) = text.strip_prefix(b"~") {
        let end = position(1, terminator)?;
        return Some((substring(value, &range[..end - 1]), &text[end + 1..]));
    }
    let equals = position(0, b'=')?;
    let end = position(equals + 1, terminator)?;
    let result = replace(value, &text[..equals], &text[equals + 1..end])?;
    Some((result, &text[end + 1..]))
}

/// A negative start or length counts from the end of the value.
fn substring(value: &[u8], range: &[u8]) -> Vec<u8> {
    let characters: Vec<&[u8]> = characters(value).collect();
    let count = characters.len() as i64;
    let mut numbers = range.splitn(2, |&byte| byte == b',').map(leading_number);

    let start = numbers.next().unwrap_or(0);
    let start = if start < 0 { count.saturating_add(start) } else { start }.clamp(0, count);
    let end = match numbers.next() {
        None => count,
        Some(length) if length < 0 => count.saturating_add(length),
        Some(length) => start.saturating_add(length),
    }
    .clamp(start, count);
    characters[start as usize..end as usize].concat()
}

/// Reads a number the way cmd.exe does: what cannot be read counts as zero.
fn leading_number(text: &[u8]) -> i64 {
    let (sign, digits) = match text {
        [b'-', digits @ ..] => (-1, digits),
        _ => (1, text),
    };
    let magnitude = digits
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .fold(0i64, |number, byte| {
            number.saturating_mul(10).saturating_add(i64::from(byte - b'0'))
        });
    sign * magnitude
}

/// Replaces all matches, or with a leading `*` everything up to the first one.
/// `None` for an empty search text.
fn replace(value: &[u8], search: &[u8], replacement: &[u8]) -> Option<Vec<u8>> {
    let (from_start, search) = match search.strip_prefix(b"*") {
        Some(search) => (true, search),
        None => (false, search),
    };
    let needle: Vec<Vec<u8>> = characters(search).map(fold).collect();
    if needle.is_empty() {
        return None;
    }
    let original: Vec<&[u8]> = characters(value).collect();
    let folded: Vec<Vec<u8>> = original.iter().map(|character| fold(character)).collect();

    let mut result = Vec::new();
    let mut index = 0;
    while index < original.len() {
        if folded[index..].starts_with(&needle) {
            if from_start {
                return Some([replacement, &original[index + needle.len()..].concat()].concat());
            }
            result.extend_from_slice(replacement);
            index += needle.len();
        } else {
            result.extend_from_slice(original[index]);
            index += 1;
        }
    }
    Some(if from_start { value.to_vec() } else { result })
}
