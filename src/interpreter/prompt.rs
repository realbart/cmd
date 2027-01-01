//! The prompt text, built from the `PROMPT` variable.

use super::help;
use super::session::Session;
use std::io;

const PROMPT_VARIABLE: &[u8] = b"PROMPT";
const DEFAULT_PROMPT: &[u8] = b"$P$G";
const CODE: u8 = b'$';

pub(super) const HELP_TEXT: &[u8] = b"PROMPT [text]\n\
\n\
Changes the command prompt. With no text, restores the default prompt.\n\
\n\
  $$   Dollar sign ($)               $A   Ampersand (&)\n\
  $B   Vertical bar (|)              $C   Left parenthesis\n\
  $E   Escape character              $F   Right parenthesis\n\
  $G   Greater-than sign (>)         $L   Less-than sign (<)\n\
  $P   Current drive and path        $Q   Equal sign (=)\n\
  $S   Space                         $_   New line\n\
";

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii_start();
    if argument.trim_ascii_end().eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"PROMPT");
    }
    if argument.is_empty() {
        session.set_variable(PROMPT_VARIABLE, DEFAULT_PROMPT);
    } else {
        session.set_variable(PROMPT_VARIABLE, argument);
    }
    Ok(())
}

pub fn render(session: &Session) -> Vec<u8> {
    let template = session
        .variables
        .get(PROMPT_VARIABLE)
        .unwrap_or(DEFAULT_PROMPT);
    let mut prompt = Vec::new();
    let mut bytes = template.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == CODE {
            if let Some(code) = bytes.next() {
                append_code(&mut prompt, session, code);
            }
        } else {
            prompt.push(byte);
        }
    }
    prompt
}

/// Codes that are not supported, like unknown ones, add nothing.
fn append_code(prompt: &mut Vec<u8>, session: &Session, code: u8) {
    let character = match code.to_ascii_uppercase() {
        b'P' => {
            prompt.extend(session.drives.current().to_string().into_bytes());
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
