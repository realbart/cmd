//! Everything that depends on the operating system. Only Unix is implemented.

#![cfg(unix)]

mod copy;
mod encoding;
mod handles;

pub use copy::{exit_copy, fork, wait_for};
pub use encoding::locale_excludes_emoji;
pub use handles::{keep_private, pipe, Handles, NULL_DEVICE};

use std::ffi::{CStr, CString, OsStr, OsString};
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd;
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// A command ended by a signal reports this plus the signal number, as shells do.
const SIGNAL_STATUS_BASE: i32 = 128;
const NONE: i32 = 0;
/// Write permission for the group and for everyone else.
const WRITABLE_BY_OTHERS: u32 = 0o022;
const ROOT: u32 = 0;

/// Pins a Linux path before opening it, so a replacement cannot become a device.
#[cfg(target_os = "linux")]
pub fn open_config(path: &Path) -> io::Result<File> {
    let pinned = OpenOptions::new().read(true).custom_flags(libc::O_PATH).open(path)?;
    if !pinned.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "configuration must be a regular file"));
    }
    let fd_path = format!("/proc/self/fd/{}", pinned.as_raw_fd());
    File::open(fd_path).map_err(|error| {
        io::Error::other(format!("cannot open pinned configuration: {error}"))
    })
}

/// Opens a configuration path without waiting for a FIFO writer.
#[cfg(not(target_os = "linux"))]
pub fn open_config(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path)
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

/// Standard input without a buffer, so that programs find what was not read.
pub fn standard_input() -> impl Read {
    // SAFETY: the descriptor stays open for the whole process, and `ManuallyDrop`
    // keeps the file from closing it.
    StandardInput(ManuallyDrop::new(unsafe { File::from_raw_fd(libc::STDIN_FILENO) }))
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
        if slot.compare_exchange(NONE, child, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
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
        let mut guard = Self { previous: Vec::new() };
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

/// Restores the terminal that a command, possibly crashed, left changed. It does
/// nothing when `bat` runs in the background: the settings then belong to others.
/// Neither does it in a part of a pipe, as the other parts may still use them.
pub struct TerminalGuard {
    saved: Option<libc::termios>,
}

impl TerminalGuard {
    pub fn capture() -> Self {
        // SAFETY: these calls only read process state and write `settings`.
        let saved = unsafe {
            let mut settings = std::mem::zeroed();
            let foreground = !IN_COPY.load(Ordering::SeqCst)
                && libc::tcgetpgrp(libc::STDIN_FILENO) == libc::getpgrp();
            (foreground && libc::tcgetattr(libc::STDIN_FILENO, &mut settings) == 0)
                .then_some(settings)
        };
        Self { saved }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let Some(settings) = self.saved else {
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
            libc::tcsetpgrp(libc::STDIN_FILENO, libc::getpgrp());
            libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &settings);
            libc::pthread_sigmask(libc::SIG_SETMASK, &previous, std::ptr::null_mut());
        }
    }
}
