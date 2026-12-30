//! The variables of one command session.

use std::collections::BTreeMap;

use crate::text::fold;

/// Names are looked up without regard to case, as in cmd.exe.
#[derive(Clone, Debug, Default)]
pub struct Variables {
    /// Keyed by the folded name; holds the name as first defined, and the value.
    entries: BTreeMap<Vec<u8>, (Vec<u8>, Vec<u8>)>,
    /// Like `%CD%`: not part of the environment, and hidden by a variable of
    /// the same name.
    dynamic: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl Variables {
    /// Gives a value to a variable that `bat` keeps up to date itself.
    pub fn set_dynamic(&mut self, name: &[u8], value: Vec<u8>) {
        self.dynamic.insert(fold(name), value);
    }

    /// Defines a variable. An empty value removes it, like `SET name=`.
    pub fn set(&mut self, name: &[u8], value: &[u8]) {
        if value.is_empty() {
            self.entries.remove(&fold(name));
        } else {
            self.import(name, value);
        }
    }

    /// Copies an inherited value, including an empty one.
    pub fn import(&mut self, name: &[u8], value: &[u8]) {
        let entry = self.entries.entry(fold(name)).or_insert_with(|| (name.to_vec(), Vec::new()));
        entry.1 = value.to_vec();
    }

    pub fn get(&self, name: &[u8]) -> Option<&[u8]> {
        let defined = self.entry(name).map(|(_, value)| value);
        defined.or_else(|| self.dynamic.get(&fold(name)).map(Vec::as_slice))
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
