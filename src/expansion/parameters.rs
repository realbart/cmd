//! The parameters of a batch file: `%0` to `%9` and `%*`.

use super::UnsupportedModifier;

const QUOTE: &[u8] = b"\"";

#[derive(Debug, Default)]
pub struct Arguments {
    /// `%0` first.
    pub values: Vec<Vec<u8>>,
    /// The text of `%*`: everything after the command, as it was typed.
    pub all: Vec<u8>,
}

impl Arguments {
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
