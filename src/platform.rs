//! Everything that depends on the operating system. Only Unix is implemented.

#![cfg(unix)]

mod copy;
mod encoding;
mod handles;
mod state_files;

pub use copy::{exit_copy, fork, wait_for};
pub use encoding::locale_excludes_emoji;
pub use handles::{keep_private, pipe, Handles, NULL_DEVICE};
pub(crate) use state_files::{create_state_file, open_state_file, rename_state_file};

use std::ffi::{CStr, CString, OsStr, OsString};
use std::fs::{File, Metadata, OpenOptions, Permissions};
use std::io::{self, IsTerminal, Read};
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// A command ended by a signal reports this plus the signal number, as shells do.
const SIGNAL_STATUS_BASE: i32 = 128;
const NONE: i32 = 0;
/// Write permission for the group and for everyone else.
const WRITABLE_BY_OTHERS: u32 = 0o022;
const ROOT: u32 = 0;

/// Pins a Linux path before opening it, so a replacement cannot become a device.
#[cfg(target_os = "linux")]
pub fn open_config(path: &Path) -> io::Result<File> {
    let pinned = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH)
        .open(path)?;
    if !pinned.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "configuration must be a regular file",
        ));
    }
    let fd_path = format!("/proc/self/fd/{}", pinned.as_raw_fd());
    File::open(fd_path)
        .map_err(|error| io::Error::other(format!("cannot open pinned configuration: {error}")))
}

/// Opens a configuration path without waiting for a FIFO writer.
#[cfg(not(target_os = "linux"))]
pub fn open_config(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
}

/// Whether only the current user or the administrator can change a file.
pub fn is_protected(metadata: &Metadata) -> bool {
    // SAFETY: `geteuid` cannot fail and takes no arguments.
    let user = unsafe { libc::geteuid() };
    metadata.mode() & WRITABLE_BY_OTHERS == 0 && [user, ROOT].contains(&metadata.uid())
}

/// Whether only the administrator can change a file.
pub fn is_administrators(metadata: &Metadata) -> bool {
    metadata.mode() & WRITABLE_BY_OTHERS == 0 && metadata.uid() == ROOT
}

/// Whether a state file is owned by this account and cannot be read by others.
pub fn is_private(metadata: &Metadata) -> bool {
    metadata.mode() & 0o077 == 0 && is_owned_by_current_user(metadata)
}

pub(crate) fn is_owned_by_current_user(metadata: &Metadata) -> bool {
    // SAFETY: `geteuid` cannot fail and takes no arguments.
    metadata.uid() == unsafe { libc::geteuid() }
}

/// Whether an open file has exactly one directory entry.
pub(crate) fn has_one_link(metadata: &Metadata) -> bool {
    metadata.nlink() == 1
}

pub(crate) fn same_file(first: &Metadata, second: &Metadata) -> bool {
    first.dev() == second.dev() && first.ino() == second.ino()
}

pub(crate) fn open_directory_no_follow(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
}

pub(crate) fn open_directory_for_permissions(path: &Path) -> io::Result<File> {
    let result = open_directory_no_follow(path);
    #[cfg(target_os = "linux")]
    if result
        .as_ref()
        .is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
    {
        return OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(path);
    }
    result
}

pub(crate) fn protect_directory(directory: &File, mode: u32) -> io::Result<()> {
    let result = directory.set_permissions(Permissions::from_mode(mode));
    #[cfg(target_os = "linux")]
    if result
        .as_ref()
        .is_err_and(|error| error.raw_os_error() == Some(libc::EBADF))
    {
        return chmod_pinned_directory(directory, mode);
    }
    result
}

#[cfg(target_os = "linux")]
fn chmod_pinned_directory(directory: &File, mode: u32) -> io::Result<()> {
    // O_PATH descriptors cannot be fchmod'd; their procfs entries pin the target.
    let proc_fds = File::open("/proc/self/fd")?;
    let mut information = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: the descriptor is valid and the output buffer is writable.
    if unsafe { libc::fstatfs(proc_fds.as_raw_fd(), information.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fstatfs succeeded and initialized the buffer.
    let information = unsafe { information.assume_init() };
    if information.f_type != libc::PROC_SUPER_MAGIC as _ {
        return Err(io::Error::other("/proc/self/fd is not procfs"));
    }
    let name = CString::new(directory.as_raw_fd().to_string())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    // SAFETY: both descriptors and the NUL-terminated name remain valid.
    if unsafe { libc::fchmodat(proc_fds.as_raw_fd(), name.as_ptr(), mode, 0) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn is_executable(file: &Path) -> bool {
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return false;
    }
    let Ok(path) = CString::new(file.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `path` is NUL-terminated and remains valid for the call.
    unsafe { libc::faccessat(libc::AT_FDCWD, path.as_ptr(), libc::X_OK, libc::AT_EACCESS) == 0 }
}

/// Whether the OS did not recognize the executable format.
pub fn needs_shell(error: &io::Error) -> bool {
    error.raw_os_error() == Some(libc::ENOEXEC)
}

/// What a program sees as the name it was started with.
pub fn set_program_name(command: &mut Command, name: &OsStr) {
    command.arg0(name);
}

/// The home directory in the account database; `HOME` is not consulted, as
/// whoever starts `bat` can set it to anything.
pub fn home_directory() -> Option<PathBuf> {
    let mut buffer = vec![0; 1024];
    loop {
        // SAFETY: an all-zero `passwd` is valid; the call fills it with pointers
        // into `buffer`, which outlives their use.
        let mut account: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found = std::ptr::null_mut();
        let status = unsafe {
            libc::getpwuid_r(
                libc::geteuid(),
                &mut account,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        if status == libc::ERANGE {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }

        if status != 0 || found.is_null() || account.pw_dir.is_null() {
            return None;
        }
        // SAFETY: a found account holds a terminated string.
        let directory = unsafe { CStr::from_ptr(account.pw_dir) };
        let directory = PathBuf::from(to_os(directory.to_bytes()));
        return (directory.is_absolute() && directory.is_dir()).then_some(directory);
    }
}

/// The host name used to isolate shared state for this machine.
pub fn host_name() -> io::Result<String> {
    // SAFETY: `uname` fills `system` and the nodename member is NUL-terminated
    // by the OS on success.
    let mut system: libc::utsname = unsafe { std::mem::zeroed() };
    if unsafe { libc::uname(&mut system) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `uname` was successful and `nodename` is an array inside `system`.
    let nodename = unsafe { CStr::from_ptr(system.nodename.as_ptr()) };
    String::from_utf8(nodename.to_bytes().to_vec())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// The Linux boot identifier; unsupported Unix hosts report an explicit blocker.
#[cfg(target_os = "linux")]
pub fn boot_identity() -> io::Result<String> {
    let identity = std::fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let identity = identity.trim();
    if identity.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty boot identity",
        ));
    }
    Ok(identity.to_owned())
}

#[cfg(not(target_os = "linux"))]
pub fn boot_identity() -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "shared state boot identity is not implemented on this Unix host",
    ))
}

/// Maximum number of children that can receive forwarded signals at once.
pub const MAX_CHILDREN: usize = 64;
/// The processes that signals sent to `bat` are passed on to.
static CHILDREN: [AtomicI32; MAX_CHILDREN] = [const { AtomicI32::new(NONE) }; MAX_CHILDREN];
/// The signal that asked `bat` to end while a command was running.
static ENDING: AtomicI32 = AtomicI32::new(NONE);
/// Whether this process is a copy that runs a part of a pipe.
static IN_COPY: AtomicBool = AtomicBool::new(false);

/// The bytes of a name or value of the operating system.
pub fn into_bytes(text: OsString) -> Vec<u8> {
    text.into_vec()
}

pub fn to_os(bytes: &[u8]) -> OsString {
    OsString::from_vec(bytes.to_vec())
}

/// Takes the exclusive lock used by a shared state file.
pub fn lock_exclusive(file: &mut File) -> io::Result<()> {
    // SAFETY: the descriptor belongs to `file` and remains open for the call.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Releases a shared state lock.
pub fn unlock(file: &mut File) -> io::Result<()> {
    // SAFETY: the descriptor belongs to `file` and remains open for the call.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Standard input without a buffer, so that programs find what was not read.
pub fn standard_input() -> impl Read {
    // SAFETY: the descriptor stays open for the whole process, and `ManuallyDrop`
    // keeps the file from closing it.
    StandardInput(ManuallyDrop::new(unsafe {
        File::from_raw_fd(libc::STDIN_FILENO)
    }))
}

/// Gives the DOSKEY line editor byte-wise input, restoring the terminal before
/// a command starts.
pub struct LineEditingGuard {
    saved: libc::termios,
}

impl LineEditingGuard {
    pub fn enter() -> io::Result<Self> {
        let mut saved = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut saved) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut editing = saved;
        editing.c_lflag &= !(libc::ICANON | libc::ECHO);
        editing.c_cc[libc::VMIN] = 1;
        editing.c_cc[libc::VTIME] = 0;
        if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &editing) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { saved })
    }
}

impl Drop for LineEditingGuard {
    fn drop(&mut self) {
        // A missing terminal cannot be restored; do not touch another descriptor.
        let _ = unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.saved) };
    }
}

/// The columns of attached standard output; `None` for redirected output.
pub fn terminal_width() -> Option<usize> {
    if !io::stdout().is_terminal() {
        return None;
    }

    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) };
    (result == 0 && size.ws_col != 0).then_some(usize::from(size.ws_col))
}

/// The rows attached to standard output; `None` for redirected output.
pub fn terminal_height() -> Option<usize> {
    if !io::stdout().is_terminal() {
        return None;
    }
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) };
    (result == 0 && size.ws_row != 0).then_some(usize::from(size.ws_row))
}

/// Bytes available to this unprivileged process on the filesystem containing path.
pub fn available_bytes(path: &std::path::Path) -> io::Result<u64> {
    let path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains NUL"))?;
    let mut value = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    check(unsafe { libc::statvfs(path.as_ptr(), value.as_mut_ptr()) })?;
    let value = unsafe { value.assume_init() };
    Ok(value.f_bavail.saturating_mul(value.f_frsize))
}

/// A deterministic UTC timestamp fallback for platforms without a culture provider.
pub fn format_utc_time(time: SystemTime, four_digit_year: bool) -> Option<String> {
    let seconds = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let seconds = i64::try_from(seconds).ok()?;
    let mut value = libc::tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null_mut(),
    };
    if unsafe { libc::gmtime_r(&seconds, &mut value).is_null() } {
        return None;
    }
    let year = value.tm_year + 1900;
    Some(if four_digit_year {
        format!(
            "{year:04}-{:02}-{:02} {:02}:{:02}",
            value.tm_mon + 1,
            value.tm_mday,
            value.tm_hour,
            value.tm_min
        )
    } else {
        format!(
            "{:02}-{:02}-{:02} {:02}:{:02}",
            year % 100,
            value.tm_mon + 1,
            value.tm_mday,
            value.tm_hour,
            value.tm_min
        )
    })
}

struct StandardInput(ManuallyDrop<File>);

impl Read for StandardInput {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

/// The exit status for `bat` if it was asked to end while a command ran.
pub fn end_requested() -> Option<i32> {
    let signal = ENDING.load(Ordering::SeqCst);
    (signal != NONE).then_some(SIGNAL_STATUS_BASE + signal)
}

/// Runs a program on the caller's terminal or streams and returns its exit status,
/// leaving the terminal as it was before.
pub fn run_in_foreground(command: &mut Command) -> io::Result<i32> {
    let _terminal = TerminalGuard::capture();
    let _signals = guard_signals()?;
    let mut child = command.spawn()?;
    let id = child.id() as i32;
    track(id);
    let status = child.wait();
    untrack(id);
    status.map(exit_code)
}

/// Keeps `bat` alive while others run, until the result is dropped.
pub fn guard_signals() -> io::Result<SignalGuard> {
    SignalGuard::for_command()
}

fn track(child: i32) {
    for slot in &CHILDREN {
        if slot
            .compare_exchange(NONE, child, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            break;
        }
    }
    // The signal may have arrived before the child existed.
    signal_process(child, ENDING.load(Ordering::SeqCst));
}

fn untrack(child: i32) {
    for slot in &CHILDREN {
        // Failing means that the slot holds another child.
        let _ = slot.compare_exchange(child, NONE, Ordering::SeqCst, Ordering::SeqCst);
    }
}

fn forget_children() {
    for slot in &CHILDREN {
        slot.store(NONE, Ordering::SeqCst);
    }
}

fn exit_code(status: ExitStatus) -> i32 {
    status
        .code()
        .or_else(|| status.signal().map(|signal| SIGNAL_STATUS_BASE + signal))
        .expect("a process that was waited for has exited or was signalled")
}

/// Ending `bat` must end the command, or both would be left reading the terminal.
extern "C" fn forward(signal: libc::c_int) {
    ENDING.store(signal, Ordering::SeqCst);
    for slot in &CHILDREN {
        signal_process(slot.load(Ordering::SeqCst), signal);
    }
}

fn signal_process(process: i32, signal: libc::c_int) {
    if process != NONE && signal != NONE {
        // SAFETY: `kill` is async-signal-safe and takes no pointers.
        unsafe {
            libc::kill(process, signal);
        }
    }
}

/// The terminal sends these to the command as well; `bat` only has to survive them.
extern "C" fn outlive(_: libc::c_int) {}

/// Keeps Ctrl+C from ending a session at its prompt. It interrupts the read, so
/// that the session can start a new line.
pub struct SessionSignals {
    _guard: SignalGuard,
}

impl SessionSignals {
    pub fn install() -> io::Result<Self> {
        let handlers: [(libc::c_int, Handler); 2] =
            [(libc::SIGINT, outlive), (libc::SIGQUIT, outlive)];
        SignalGuard::install(&handlers, 0).map(|guard| Self { _guard: guard })
    }
}

type Handler = extern "C" fn(libc::c_int);

/// Handles signals until it is dropped. Caught signals, unlike ignored ones, are
/// reset to their default in commands.
pub struct SignalGuard {
    previous: Vec<(libc::c_int, libc::sigaction)>,
}

impl SignalGuard {
    /// The handlers that protect `bat` while a command runs.
    fn for_command() -> io::Result<Self> {
        let handlers: [(libc::c_int, Handler); 4] = [
            (libc::SIGINT, outlive),
            (libc::SIGQUIT, outlive),
            (libc::SIGHUP, forward),
            (libc::SIGTERM, forward),
        ];
        Self::install(&handlers, libc::SA_RESTART)
    }

    fn install(handlers: &[(libc::c_int, Handler)], flags: libc::c_int) -> io::Result<Self> {
        let mut guard = Self {
            previous: Vec::new(),
        };
        for &(signal, handler) in handlers {
            let previous = current_action(signal)?;
            // Whoever started `bat` wants this signal ignored, also by the command.
            if previous.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            // SAFETY: an all-zero `sigaction` is valid: no flags and an empty mask.
            let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
            action.sa_sigaction = handler as libc::sighandler_t;
            action.sa_flags = flags;
            set_action(signal, &action)?;
            guard.previous.push((signal, previous));
        }
        Ok(guard)
    }
}

impl Drop for SignalGuard {
    fn drop(&mut self) {
        for (signal, action) in &self.previous {
            // Failure is impossible for a signal whose action was set before, and
            // `bat` is about to exit anyway.
            let _ = set_action(*signal, action);
        }
    }
}

fn current_action(signal: libc::c_int) -> io::Result<libc::sigaction> {
    // SAFETY: the structure is only written by the call.
    let mut action = unsafe { std::mem::zeroed() };
    check(unsafe { libc::sigaction(signal, std::ptr::null(), &mut action) })?;
    Ok(action)
}

fn set_action(signal: libc::c_int, action: &libc::sigaction) -> io::Result<()> {
    // SAFETY: the handlers installed here only use async-signal-safe operations.
    check(unsafe { libc::sigaction(signal, action, std::ptr::null_mut()) })
}

fn check(result: libc::c_int) -> io::Result<()> {
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Restores the controlling terminal that a command, possibly crashed, left
/// changed. It does nothing when `bat` runs in the background: the settings then
/// belong to others.
/// Neither does it in a part of a pipe, as the other parts may still use them.
pub struct TerminalGuard {
    saved: Option<(OwnedFd, libc::termios)>,
}

impl TerminalGuard {
    pub fn capture() -> Self {
        let saved = if IN_COPY.load(Ordering::SeqCst) {
            None
        } else {
            // Without a controlling terminal, or a private handle to it, there
            // is no safe target to restore.
            File::open("/dev/tty").ok().and_then(|terminal| {
                let terminal = keep_private(terminal).ok()?;
                // SAFETY: these calls only read process state and write `settings`.
                let settings = unsafe {
                    let handle = terminal.as_raw_fd();
                    let mut settings = std::mem::zeroed();
                    let foreground = libc::tcgetpgrp(handle) == libc::getpgrp();
                    (foreground && libc::tcgetattr(handle, &mut settings) == 0).then_some(settings)
                };
                settings.map(|settings| (terminal, settings))
            })
        };
        Self { saved }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let Some((terminal, settings)) = &self.saved else {
            return;
        };
        // SAFETY: the signal sets and settings are valid for the duration of the calls.
        unsafe {
            // A killed shell can leave `bat` in the background, where changing the
            // terminal would stop it unless SIGTTOU is blocked.
            let mut blocked: libc::sigset_t = std::mem::zeroed();
            let mut previous: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut blocked);
            libc::sigaddset(&mut blocked, libc::SIGTTOU);
            libc::pthread_sigmask(libc::SIG_BLOCK, &blocked, &mut previous);
            // Failures mean that the terminal is gone, so nothing is left to restore
            // and nowhere to report it.
            let handle = terminal.as_raw_fd();
            libc::tcsetpgrp(handle, libc::getpgrp());
            libc::tcsetattr(handle, libc::TCSANOW, settings);
            libc::pthread_sigmask(libc::SIG_SETMASK, &previous, std::ptr::null_mut());
        }
    }
}
