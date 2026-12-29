//! Copies of the running `bat`, one for each part of a pipe.

use super::{exit_code, forget_children, track, untrack, IN_COPY};
use std::io::{self, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::sync::atomic::Ordering;

/// Continues in two processes. The parent gets the id of the copy, which gets `None`.
pub fn fork() -> io::Result<Option<i32>> {
    // SAFETY: `bat` has a single thread, so no lock can be held by another one and
    // the copy may go on running Rust code.
    let child = unsafe { libc::fork() };
    super::check(child)?;
    if child == 0 {
        IN_COPY.store(true, Ordering::SeqCst);
        forget_children();
        return Ok(None);
    }
    track(child);
    Ok(Some(child))
}

/// Ends a copy, leaving whatever else the original would do at its end to it.
pub fn exit_copy(status: i32) -> ! {
    // A reader that has gone needs no output.
    let _ = io::stdout().flush();
    // SAFETY: `_exit` does not return and takes no pointers.
    unsafe { libc::_exit(status) }
}

/// The exit status of a copy, once it has ended.
pub fn wait_for(child: i32) -> io::Result<i32> {
    let mut status = 0;
    loop {
        // SAFETY: `status` is only written by the call.
        match super::check(unsafe { libc::waitpid(child, &mut status, 0) }) {
            Ok(()) => break,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    untrack(child);
    Ok(exit_code(ExitStatus::from_raw(status)))
}
