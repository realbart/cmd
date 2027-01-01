//! The parameters of a batch file: `%0` to `%9` and `%*`.

use super::{path_modifiers, UnsupportedModifier};
use crate::search_path;
use crate::variables::Variables;

const QUOTE: &[u8] = b"\"";

#[derive(Clone, Debug, Default)]
pub struct Arguments {
    /// `%0` first.
    pub values: Vec<Vec<u8>>,
    /// The text of `%*`: everything after the command, as it was typed.
    pub all: Vec<u8>,
    resolved_zero: Option<Vec<u8>>,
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
        Self {
            values,
            all,
            resolved_zero: None,
        }
    }

    pub fn with_resolved_zero(mut self, path: Option<Vec<u8>>) -> Self {
        self.resolved_zero = path;
        self
    }

    pub fn resolved_zero(&self) -> Option<Vec<u8>> {
        self.resolved_zero.clone()
    }

    /// Expands the parameter at the start of `text`, which follows a `%`, and
    /// returns what comes after it. `None` means that it is not a parameter.
    pub(super) fn expand<'a>(
        &self,
        text: &'a [u8],
        output: &mut Vec<u8>,
        drives: Option<&crate::drives::Drives>,
        variables: &Variables,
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
            [b'~', rest @ ..] => {
                let Some(modifier_end) = rest.iter().position(|byte| byte.is_ascii_digit()) else {
                    return Err(UnsupportedModifier);
                };
                let digit = rest[modifier_end];
                let modifiers = &rest[..modifier_end];
                let path_modifiers = modifiers
                    .windows(b"$PATH:".len())
                    .position(|bytes| bytes.eq_ignore_ascii_case(b"$PATH:"))
                    .map(|start| (&modifiers[..start], &modifiers[start + 6..]));
                if path_modifiers.is_none()
                    && modifiers.iter().any(|byte| !byte.is_ascii_alphabetic())
                {
                    return Err(UnsupportedModifier);
                }
                if let Some((prefix, remainder)) = path_modifiers {
                    if !remainder.is_empty() {
                        return Err(UnsupportedModifier);
                    }
                    let drives = drives.ok_or(UnsupportedModifier)?;
                    let Some(found) = find_on_path(drives, variables, self.value(digit)) else {
                        return Ok(Some(&rest[modifier_end + 1..]));
                    };
                    output.extend_from_slice(&path_modifiers::apply(
                        drives,
                        found.as_bytes(),
                        prefix,
                        Some(found.as_bytes()),
                    )?);
                } else if modifiers.is_empty() {
                    output.extend_from_slice(unquoted(self.value(digit)));
                } else {
                    let drives = drives.ok_or(UnsupportedModifier)?;
                    let full = (digit == b'0')
                        .then_some(self.resolved_zero.as_deref())
                        .flatten();
                    output.extend_from_slice(&path_modifiers::apply(
                        drives,
                        self.value(digit),
                        modifiers,
                        full,
                    )?);
                }

                fn find_on_path(
                    drives: &crate::drives::Drives,
                    variables: &Variables,
                    name: &[u8],
                ) -> Option<String> {
                    let name = std::str::from_utf8(name).ok()?;
                    let name = name.trim_matches('"');
                    let path = variables.get(b"PATH")?;
                    let path = std::str::from_utf8(path).ok()?;
                    for directory in search_path::entries(path) {
                        let candidate = if directory.ends_with('\\') {
                            format!("{directory}{name}")
                        } else {
                            format!("{directory}\\{name}")
                        };
                        if drives
                            .native(&candidate)
                            .is_ok_and(|native| native.is_file())
                        {
                            return drives.shown(&candidate).ok();
                        }
                    }
                    None
                }
                &rest[modifier_end + 1..]
            }
            _ => return Ok(None),
        };
        Ok(Some(rest))
    }

    fn value(&self, digit: u8) -> &[u8] {
        self.values
            .get(usize::from(digit - b'0'))
            .map_or(&[], Vec::as_slice)
    }
}

/// `%~1` removes the quotes around a parameter.
fn unquoted(value: &[u8]) -> &[u8] {
    let value = value.strip_prefix(QUOTE).unwrap_or(value);
    value.strip_suffix(QUOTE).unwrap_or(value)
}
