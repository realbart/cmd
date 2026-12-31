//! Paths as typed on a command line.

use crate::drives::PathError;

/// A path as typed, without its quotes.
pub fn without_quotes(typed: &[u8]) -> Result<String, PathError> {
    let path = typed.iter().copied().filter(|&byte| byte != b'"').collect();
    // Windows names are text; other bytes cannot name anything.
    String::from_utf8(path).map_err(|_| PathError::NoSuchPath)
}

/// Splits quoted file operands while retaining quotes for `without_quotes`.
pub fn file_operands(text: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut words = Vec::new();
    let mut word = Vec::new();
    let mut quoted = false;
    for byte in text {
        match byte {
            b'"' => {
                quoted = !quoted;
                word.push(*byte);
            }
            byte if byte.is_ascii_whitespace() && !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            byte => word.push(*byte),
        }
    }
    if quoted {
        return None;
    }
    if !word.is_empty() {
        words.push(word);
    }
    Some(words)
}
