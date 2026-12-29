//! The variables of one command session.

use std::collections::BTreeMap;

use crate::text::fold;

/// Names are looked up without regard to case, as in cmd.exe.
#[derive(Debug, Default)]
pub struct Variables {
    /// Keyed by the folded name; holds the name as first defined, and the value.
    entries: BTreeMap<Vec<u8>, (Vec<u8>, Vec<u8>)>,
}

impl Variables {
    /// Defines a variable. An empty value removes it, like `SET name=`.
    pub fn set(&mut self, name: &[u8], value: &[u8]) {
        let key = fold(name);
        if value.is_empty() {
            self.entries.remove(&key);
        } else {
            let entry = self.entries.entry(key).or_insert_with(|| (name.to_vec(), Vec::new()));
            entry.1 = value.to_vec();
        }
    }

    pub fn get(&self, name: &[u8]) -> Option<&[u8]> {
        self.entry(name).map(|(_, value)| value)
    }

    /// The name as it was defined, and the value.
    pub fn entry(&self, name: &[u8]) -> Option<(&[u8], &[u8])> {
        let (name, value) = self.entries.get(&fold(name))?;
        Some((name, value))
    }

    /// All variables, sorted by name without regard to case.
    pub fn iter(&self) -> impl Iterator<Item = (&[u8], &[u8])> {
        self.entries.values().map(|(name, value)| (name.as_slice(), value.as_slice()))
    }
}
