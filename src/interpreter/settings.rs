//! Session settings that startup options choose, the `bat` forms of `cmd`'s
//! `/Q` and `/V`.

use std::ffi::{OsStr, OsString};

/// Starts a session with echo off.
pub const QUIET_OPTION: &str = "-q";
/// The long form of [`QUIET_OPTION`].
pub const QUIET_LONG_OPTION: &str = "--quiet";
/// Turns delayed expansion on, or with `=on` or `=off` explicitly.
pub const DELAYED_EXPANSION_OPTION: &str = "--delayed-expansion";

/// What a session starts with.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    /// Whether echo starts off.
    pub quiet: bool,
    /// Whether `!name!` is expanded when a command runs.
    pub delayed_expansion: bool,
    /// The first option given, which only a session can honor.
    first_option: Option<String>,
}

impl Settings {
    /// Takes `argument` if it is a settings option. `Ok(false)` means it is not
    /// one; an error explains a value that is not valid.
    pub fn accept(&mut self, argument: &OsStr) -> Result<bool, String> {
        let Some(text) = argument.to_str() else {
            return Ok(false);
        };
        match text {
            QUIET_OPTION | QUIET_LONG_OPTION => self.quiet = true,
            DELAYED_EXPANSION_OPTION => self.delayed_expansion = true,
            _ => match text
                .strip_prefix(DELAYED_EXPANSION_OPTION)
                .and_then(|v| v.strip_prefix('='))
            {
                Some("on") => self.delayed_expansion = true,
                Some("off") => self.delayed_expansion = false,
                Some(_) => {
                    return Err(format!(
                        "{DELAYED_EXPANSION_OPTION} takes on or off, not {text:?}"
                    ));
                }
                None => return Ok(false),
            },
        }
        self.first_option.get_or_insert_with(|| text.to_owned());
        Ok(true)
    }

    /// Refuses options when `arguments` run one program, which has no session.
    pub fn check_command(&self, arguments: &[OsString]) -> Result<(), String> {
        match &self.first_option {
            Some(option) if !super::starts_session(arguments) => Err(format!(
                "{option} needs a session: use it with -c, -k or no command, not with PROGRAM"
            )),
            _ => Ok(()),
        }
    }
}
