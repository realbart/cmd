//! Labels in batch files: `:name` lines that `GOTO` moves to.

use crate::text::fold;

/// A line that starts with a colon, after blanks, is a label or a comment.
pub fn is_label(line: &[u8]) -> bool {
    line.trim_ascii_start().starts_with(b":")
}

/// The name a `GOTO` asks for, or that a label line gives: the word after the
/// colon, which `GOTO` may leave out.
pub fn name(text: &[u8]) -> &[u8] {
    let text = text.trim_ascii_start();
    let text = text.strip_prefix(b":").unwrap_or(text);
    let end = text
        .iter()
        .position(u8::is_ascii_whitespace)
        .unwrap_or(text.len());
    &text[..end]
}

/// Where the line after the first label of that name starts. Names are
/// compared without regard to case.
pub fn find(file: &[u8], wanted: &[u8]) -> Option<u64> {
    let wanted = fold(wanted);
    let mut start = 0;
    for line in file.split_inclusive(|&byte| byte == b'\n') {
        start += line.len();
        if is_label(line) && fold(name(line)) == wanted {
            return Some(start as u64);
        }
    }
    None
}
