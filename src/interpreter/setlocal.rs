//! The `SETLOCAL` command.

use super::session::Session;
use crate::text::fold;

pub fn run(session: &mut Session, rest: &[u8]) {
    session.begin_scope();
    if session.batch_depth == 0 {
        return;
    }
    for word in rest.split(|byte| byte.is_ascii_whitespace()) {
        match fold(word).as_slice() {
            b"ENABLEDELAYEDEXPANSION" => session.delayed_expansion = true,
            b"DISABLEDELAYEDEXPANSION" => session.delayed_expansion = false,
            _ => {}
        }
    }
}
