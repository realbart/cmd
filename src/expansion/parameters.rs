//! The parameters of a batch file: `%0` to `%9` and `%*`.

use super::UnsupportedModifier;

const QUOTE: &[u8] = b"\"";

#[derive(Clone, Debug, Default)]
pub struct Arguments {
    /// `%0` first.
    pub values: Vec<Vec<u8>>,
    /// The text of `%*`: everything after the command, as it was typed.
    pub all: Vec<u8>,
}

impl Arguments {
    /// `SHIFT`: drops `%from` and moves the later parameters down. `%*` keeps its text.
    pub fn shift(&mut self, from: usize) {
        if from < self.values.len() {
            self.values.remove(from);
        }
    }
    /// The parameters of `name` called with `tail`. Blanks, commas, semicolons and
    /// equal signs separate them, except inside quotes, which stay in the value.
    pub fn parse(name: &[u8], tail: &[u8]) -> Self {
        let mut values = vec![name.to_vec()];
        let mut current: Option<Vec<u8>> = None;
        let mut quoted = false;
        for &byte in tail {
            match byte {
                b' ' | b'\t' | b',' | b';' | b'=' if !quoted => values.extend(current.take()),
                _ => {
                    quoted ^= byte == b'"';
                    current.get_or_insert_default().push(byte);
                }
            }
        }
        values.extend(current);
        let all = tail.trim_ascii_start().to_vec();
        Self { values, all }
    }

    /// Expands the parameter at the start of `text`, which follows a `%`, and
    /// returns what comes after it. `None` means that it is not a parameter.
    pub(super) fn expand<'a>(
        &self,
        text: &'a [u8],
        output: &mut Vec<u8>,
    ) -> Result<Option<&'a [u8]>, UnsupportedModifier> {
        let rest = match text {
            [b'*', rest @ ..] => {
                output.extend_from_slice(&self.all);
                rest
            }
            [digit @ b'0'..=b'9', rest @ ..] => {
                output.extend_from_slice(self.value(*digit));
                rest
            }
            [b'~', digit @ b'0'..=b'9', rest @ ..] => {
                output.extend_from_slice(unquoted(self.value(*digit)));
                rest
            }
            [b'~', ..] => return Err(UnsupportedModifier),
            _ => return Ok(None),
        };
        Ok(Some(rest))
    }

    fn value(&self, digit: u8) -> &[u8] {
        self.values.get(usize::from(digit - b'0')).map_or(&[], Vec::as_slice)
    }
}

/// `%~1` removes the quotes around a parameter.
fn unquoted(value: &[u8]) -> &[u8] {
    let value = value.strip_prefix(QUOTE).unwrap_or(value);
    value.strip_suffix(QUOTE).unwrap_or(value)
}
