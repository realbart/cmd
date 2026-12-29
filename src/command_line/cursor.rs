//! The reading position within a command line.

/// Characters that cmd.exe treats as blank between the parts of a line.
pub fn is_delimiter(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b',' | b';' | b'=')
}

pub struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub fn rest(&self) -> &'a [u8] {
        &self.bytes[self.position..]
    }

    pub fn peek(&self) -> Option<u8> {
        self.rest().first().copied()
    }

    pub fn peek_second(&self) -> Option<u8> {
        self.rest().get(1).copied()
    }

    pub fn previous(&self) -> Option<u8> {
        self.position.checked_sub(1).map(|index| self.bytes[index])
    }

    pub fn advance(&mut self, count: usize) {
        self.position += count;
    }

    pub fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.advance(1);
        Some(byte)
    }

    pub fn eat(&mut self, expected: &[u8]) -> bool {
        let found = self.rest().starts_with(expected);
        if found {
            self.advance(expected.len());
        }
        found
    }

    pub fn skip_delimiters(&mut self) {
        while self.peek().is_some_and(is_delimiter) {
            self.advance(1);
        }
    }

    /// Skips delimiters and empty lines.
    pub fn skip_blank(&mut self) {
        while self.peek().is_some_and(|byte| is_delimiter(byte) || byte == b'\n') {
            self.advance(1);
        }
    }
}
