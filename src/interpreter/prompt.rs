//! The prompt text, built from the `PROMPT` variable.

use super::session::Session;
use crate::platform;
use std::env;

const PROMPT_VARIABLE: &[u8] = b"PROMPT";
const DEFAULT_PROMPT: &[u8] = b"$P$G";
const CODE: u8 = b'$';

pub fn render(session: &Session) -> Vec<u8> {
    let template = session.variables.get(PROMPT_VARIABLE).unwrap_or(DEFAULT_PROMPT);
    let mut prompt = Vec::new();
    let mut bytes = template.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == CODE {
            if let Some(code) = bytes.next() {
                append_code(&mut prompt, code);
            }
        } else {
            prompt.push(byte);
        }
    }
    prompt
}

/// Codes that are not supported, like unknown ones, add nothing.
fn append_code(prompt: &mut Vec<u8>, code: u8) {
    let character = match code.to_ascii_uppercase() {
        b'P' => {
            // A removed current directory leaves the path out of the prompt.
            if let Ok(directory) = env::current_dir() {
                prompt.extend(platform::into_bytes(directory.into_os_string()));
            }
            return;
        }
        b'A' => b'&',
        b'B' => b'|',
        b'C' => b'(',
        b'E' => 0x1b,
        b'F' => b')',
        b'G' => b'>',
        b'L' => b'<',
        b'Q' => b'=',
        b'S' => b' ',
        b'_' => b'\n',
        CODE => CODE,
        _ => return,
    };
    prompt.push(character);
}
