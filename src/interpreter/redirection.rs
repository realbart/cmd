//! Connecting the handles of a command as its redirections say.

use super::paths;
use crate::command_line::{Redirection, RedirectionKind, Target};
use crate::drives::{Drives, PathError};
use crate::platform::{self, Handles};
use crate::text::fold;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// Redirections to this name, in any directory, lead nowhere.
const NULL_NAMES: [&[u8]; 2] = [b"NUL", b"NUL:"];

/// Applies the redirections from left to right, until the result is dropped.
/// The error is the message for the user; nothing stays redirected then.
pub fn apply(drives: &Drives, redirections: &[Redirection]) -> Result<Handles, String> {
    let mut handles = Handles::default();
    for redirection in redirections {
        match &redirection.target {
            Target::Handle(other) => handles
                .duplicate(redirection.handle, *other)
                .map_err(|error| error.to_string())?,
            Target::File(typed) => {
                let path = target_path(drives, typed).map_err(|error| error.to_string())?;
                open(&path, &redirection.kind)
                    .and_then(|file| handles.connect(redirection.handle, &file))
                    .map_err(|error| message(&error, &redirection.kind))?;
            }
        }
    }
    Ok(handles)
}

fn open(path: &Path, kind: &RedirectionKind) -> io::Result<OwnedFd> {
    let file = match kind {
        RedirectionKind::Input => File::open(path),
        RedirectionKind::Output => File::create(path),
        RedirectionKind::Append => OpenOptions::new().append(true).create(true).open(path),
    };
    platform::keep_private(file?)
}

fn target_path(drives: &Drives, typed: &[u8]) -> Result<PathBuf, PathError> {
    let typed = paths::without_quotes(typed)?;
    let name = typed.rsplit(['\\', '/']).next().unwrap_or_default();
    if NULL_NAMES.contains(&fold(name.as_bytes()).as_slice()) {
        return Ok(platform::NULL_DEVICE.into());
    }
    drives.native(&typed)
}

fn message(error: &io::Error, kind: &RedirectionKind) -> String {
    match (error.kind(), kind) {
        (io::ErrorKind::NotFound, RedirectionKind::Input) => {
            "The system cannot find the file specified.".into()
        }
        (io::ErrorKind::NotFound, _) => "The system cannot find the path specified.".into(),
        (io::ErrorKind::PermissionDenied, _) => "Access is denied.".into(),
        _ => error.to_string(),
    }
}
