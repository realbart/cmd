//! Directory-relative operations for shared-state files.

use std::ffi::CString;
use std::fs::File;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, FromRawFd};

fn entry_name(name: &str) -> io::Result<CString> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid entry name",
        ));
    }
    CString::new(name).map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
}

/// Opens a regular state file relative to the pinned directory.
pub(crate) fn open_state_file(directory: &File, name: &str) -> io::Result<File> {
    let name = entry_name(name)?;
    let mut information = MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the directory and name are valid and the output buffer is writable.
    if unsafe {
        libc::fstatat(
            directory.as_raw_fd(),
            name.as_ptr(),
            information.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fstatat succeeded and initialized the buffer.
    let information = unsafe { information.assume_init() };
    if information.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "state entry is not a regular file",
        ));
    }
    // SAFETY: the descriptor and terminated entry name remain valid.
    let fd = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK | libc::O_NOCTTY,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: openat returned a new owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}

/// Creates a new private temporary file in the pinned directory.
pub(crate) fn create_state_file(directory: &File, name: &str, mode: u32) -> io::Result<File> {
    let name = entry_name(name)?;
    // SAFETY: the descriptor and terminated entry name remain valid.
    let fd = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            name.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            mode as libc::mode_t,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: openat returned a new owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}

/// Replaces an entry without resolving the directory pathname.
pub(crate) fn rename_state_file(directory: &File, source: &str, target: &str) -> io::Result<()> {
    let source = entry_name(source)?;
    let target = entry_name(target)?;
    // SAFETY: the descriptor and both terminated entry names remain valid.
    if unsafe {
        libc::renameat(
            directory.as_raw_fd(),
            source.as_ptr(),
            directory.as_raw_fd(),
            target.as_ptr(),
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
