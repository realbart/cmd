//! The handles 0-9 that commands can redirect. The files `bat` keeps open for
//! itself are moved above them.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

const FIRST_PRIVATE_HANDLE: libc::c_int = 10;
pub const NULL_DEVICE: &str = "/dev/null";

/// Moves a file out of the way of redirections.
pub fn keep_private(file: impl Into<OwnedFd>) -> io::Result<OwnedFd> {
    let file = file.into();
    duplicate_private(file.as_raw_fd())
}

/// The reading and the writing end of a new pipe.
pub fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let (reader, writer) = io::pipe()?;
    Ok((keep_private(reader)?, keep_private(writer)?))
}

fn duplicate_private(handle: libc::c_int) -> io::Result<OwnedFd> {
    // SAFETY: duplicating takes no pointers, and fails for a closed handle.
    let duplicate = unsafe { libc::fcntl(handle, libc::F_DUPFD_CLOEXEC, FIRST_PRIVATE_HANDLE) };
    super::check(duplicate)?;
    // SAFETY: the descriptor is new, so nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(duplicate) })
}

/// Handles that were connected elsewhere, until this is dropped.
#[derive(Default)]
pub struct Handles {
    /// What each handle was before; `None` if it was closed.
    saved: Vec<(libc::c_int, Option<OwnedFd>)>,
}

impl Handles {
    pub fn connect(&mut self, handle: u8, file: &OwnedFd) -> io::Result<()> {
        self.replace(handle.into(), file.as_raw_fd())
    }

    /// Makes `handle` lead to where `other` leads now, as `2>&1` does.
    pub fn duplicate(&mut self, handle: u8, other: u8) -> io::Result<()> {
        self.replace(handle.into(), other.into())
    }

    fn replace(&mut self, handle: libc::c_int, source: libc::c_int) -> io::Result<()> {
        let previous = match duplicate_private(handle) {
            Ok(previous) => Some(previous),
            Err(error) if error.raw_os_error() == Some(libc::EBADF) => None,
            Err(error) => return Err(error),
        };
        // SAFETY: `dup2` takes no pointers. No file of `bat` uses `handle`.
        super::check(unsafe { libc::dup2(source, handle) })?;
        self.saved.push((handle, previous));
        Ok(())
    }
}

impl Drop for Handles {
    fn drop(&mut self) {
        // Backwards, as one handle can have been replaced twice.
        for (handle, previous) in self.saved.drain(..).rev() {
            // SAFETY: both calls take no pointers. They cannot fail for handles
            // that were valid a moment ago.
            unsafe {
                match &previous {
                    Some(previous) => libc::dup2(previous.as_raw_fd(), handle),
                    None => libc::close(handle),
                };
            }
        }
    }
}
