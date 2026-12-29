//! Reading command lines.

use std::io::{self, Read};

pub enum Input {
    Line(Vec<u8>),
    /// Ctrl+C while waiting for input.
    Interrupted,
    End,
}

/// Reads up to and including the next newline, and not a byte more: what follows
/// may be meant for the program that the line starts.
pub fn read_line(input: &mut impl Read) -> io::Result<Input> {
    let mut line = Vec::new();
    let mut byte = [0];
    loop {
        match input.read(&mut byte) {
            Ok(0) if line.is_empty() => return Ok(Input::End),
            Ok(0) => return Ok(Input::Line(line)),
            Ok(_) if byte[0] == b'\n' => return Ok(Input::Line(line)),
            Ok(_) => line.push(byte[0]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                return Ok(Input::Interrupted)
            }
            Err(error) => return Err(error),
        }
    }
}
