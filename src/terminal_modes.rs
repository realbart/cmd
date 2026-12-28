//! Tracks which terminal emulator modes the output of a session leaves changed.

use std::collections::BTreeSet;

/// DEC private modes that are off by default: mouse reporting and its encodings,
/// focus events, bracketed paste and the alternate screen.
const SET_TO_CHANGE: [u16; 12] = [9, 1000, 1002, 1003, 1004, 1005, 1006, 1015, 2004, 47, 1047, 1049];
/// The cursor is visible by default, so resetting this mode is the change.
const CURSOR_VISIBLE: u16 = 25;

#[derive(Default)]
enum State {
    #[default]
    Ground,
    Escape,
    Bracket,
    Parameters(Vec<u16>),
}

#[derive(Default)]
pub struct TerminalModes {
    state: State,
    changed: BTreeSet<u16>,
}

impl TerminalModes {
    /// Follows forwarded output; a sequence may be split across calls.
    pub fn observe(&mut self, output: &[u8]) {
        for &byte in output {
            self.state = match (std::mem::take(&mut self.state), byte) {
                (_, 0x1b) => State::Escape,
                (State::Escape, b'[') => State::Bracket,
                (State::Escape, b'c') => {
                    self.changed.clear();
                    State::Ground
                }
                (State::Bracket, b'?') => State::Parameters(vec![0]),
                (State::Parameters(mut modes), b'0'..=b'9') => {
                    let last = modes.last_mut().expect("never empty");
                    *last = last.saturating_mul(10).saturating_add(u16::from(byte - b'0'));
                    State::Parameters(modes)
                }
                (State::Parameters(mut modes), b';') if modes.len() < 16 => {
                    modes.push(0);
                    State::Parameters(modes)
                }
                (State::Parameters(modes), b'h' | b'l') => {
                    self.apply(&modes, byte == b'h');
                    State::Ground
                }
                _ => State::Ground,
            };
        }
    }

    fn apply(&mut self, modes: &[u16], set: bool) {
        for &mode in modes {
            let changes = if mode == CURSOR_VISIBLE {
                !set
            } else if SET_TO_CHANGE.contains(&mode) {
                set
            } else {
                continue;
            };
            if changes {
                self.changed.insert(mode);
            } else {
                self.changed.remove(&mode);
            }
        }
    }

    /// The sequences that undo every change still in effect.
    pub fn revert(&self) -> String {
        self.changed
            .iter()
            .map(|&mode| {
                let action = if mode == CURSOR_VISIBLE { 'h' } else { 'l' };
                format!("\x1b[?{mode}{action}")
            })
            .collect()
    }
}
