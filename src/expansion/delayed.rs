//! Delayed expansion: `!name!`, `!name:old=new!` and `!name:~start,length!`,
//! expanded when a command runs rather than when its line is read.
//!
//! An unknown name expands to nothing, and an unmatched `!` is dropped.

use super::substitution;
use crate::variables::Variables;

const DELIMITER: u8 = b'!';

pub(super) fn expand(text: &[u8], variables: &Variables) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(mark) = rest.iter().position(|&byte| byte == DELIMITER) {
        output.extend_from_slice(&rest[..mark]);
        rest = expand_reference(&rest[mark + 1..], variables, &mut output);
    }
    output.extend_from_slice(rest);
    output
}

/// Expands the reference that follows an opening `!` and returns the text after it.
fn expand_reference<'a>(after: &'a [u8], variables: &Variables, output: &mut Vec<u8>) -> &'a [u8] {
    let Some(end) = after.iter().position(|&byte| byte == DELIMITER || byte == b':') else {
        return after;
    };
    let value = variables.get(&after[..end]);
    let rest = &after[end + 1..];
    if after[end] == DELIMITER {
        output.extend_from_slice(value.unwrap_or_default());
        return rest;
    }
    match value {
        Some(value) => match substitution::apply(value, rest, DELIMITER) {
            Some((result, rest)) => {
                output.extend_from_slice(&result);
                rest
            }
            None => rest,
        },
        None => skip_through_delimiter(rest),
    }
}

/// An unknown name with a modifier expands to nothing, modifier included.
fn skip_through_delimiter(text: &[u8]) -> &[u8] {
    match text.iter().position(|&byte| byte == DELIMITER) {
        Some(close) => &text[close + 1..],
        None => text,
    }
}
