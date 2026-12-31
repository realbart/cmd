//! The `SHIFT` command.

use super::session::Session;

pub fn run(session: &mut Session, rest: &[u8]) {
    let from = match rest.trim_ascii() {
        [b'/', digit @ b'0'..=b'9'] => usize::from(digit - b'0'),
        _ => 0,
    };
    if let Some(arguments) = session.arguments.last_mut() {
        arguments.shift(from);
    }
}
