//! Paths as typed on a command line.

use crate::drives::PathError;

/// A path as typed, without its quotes.
pub fn without_quotes(typed: &[u8]) -> Result<String, PathError> {
    let path = typed.iter().copied().filter(|&byte| byte != b'"').collect();
    // Windows names are text; other bytes cannot name anything.
    String::from_utf8(path).map_err(|_| PathError::NoSuchPath)
}
