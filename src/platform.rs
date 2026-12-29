//! Everything that depends on the operating system. Only Unix is implemented.

#![cfg(unix)]

use std::fs::Metadata;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicI32, Ordering};

/// A command ended by a signal reports this plus the signal number, as shells do.
const SIGNAL_STATUS_BASE: i32 = 128;
const NONE: i32 = 0;
/// Write permission for the group and for everyone else.
const WRITABLE_BY_OTHERS: u32 = 0o022;
const ROOT: u32 = 0;

/// Whether only the current user or the administrator can change a file.
pub fn is_protected(metadata: &Metadata) -> bool {
    // SAFETY: `geteuid` cannot fail and takes no arguments.
    let user = unsafe { libc::geteuid() };
    metadata.mode() & WRITABLE_BY_OTHERS == 0 && [user, ROOT].contains(&metadata.uid())
}

/// The command that signals sent to `bat` are passed on to.
static CHILD: AtomicI32 = AtomicI32::new(NONE);
/// A signal that arrived before the command existed.
static PENDING: AtomicI32 = AtomicI32::new(NONE);

/// Runs a program on the caller's terminal or streams and returns its exit status,
/// leaving the terminal as it was before.
pub fn run_in_foreground(command: &mut Command) -> io::Result<i32> {
    let _terminal = TerminalGuard::capture();
    let _signals = SignalGuard::install()?;
    let mut child = command.spawn()?;
    CHILD.store(child.id() as i32, Ordering::SeqCst);
    forward(PENDING.swap(NONE, Ordering::SeqCst));
    let status = child.wait();
    CHILD.store(NONE, Ordering::SeqCst);
    status.map(exit_code)
}

fn exit_code(status: ExitStatus) -> i32 {
    status
        .code()
        .or_else(|| status.signal().map(|signal| SIGNAL_STATUS_BASE + signal))
        .expect("a process that was waited for has exited or was signalled")
}

/// Ending `bat` must end the command, or both would be left reading the terminal.
extern "C" fn forward(signal: libc::c_int) {
    if signal == NONE {
        return;
    }
    match CHILD.load(Ordering::SeqCst) {
        NONE => PENDING.store(signal, Ordering::SeqCst),
        // SAFETY: `kill` is async-signal-safe and takes no pointers.
        child => unsafe {
            libc::kill(child, signal);
        },
    }
}

/// The terminal sends these to the command as well; `bat` only has to survive them.
extern "C" fn outlive(_: libc::c_int) {}

/// Handles signals while a command runs. Caught signals, unlike ignored ones, are
/// reset to their default in the command.
struct SignalGuard {
    previous: Vec<(libc::c_int, libc::sigaction)>,
}

impl SignalGuard {
    fn install() -> io::Result<Self> {
        type Handler = extern "C" fn(libc::c_int);
        let handlers: [(libc::c_int, Handler); 4] = [
            (libc::SIGINT, outlive),
            (libc::SIGQUIT, outlive),
            (libc::SIGHUP, forward),
            (libc::SIGTERM, forward),
        ];
        let mut guard = Self { previous: Vec::new() };
        for (signal, handler) in handlers {
            let previous = current_action(signal)?;
            // Whoever started `bat` wants this signal ignored, also by the command.
            if previous.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            // SAFETY: an all-zero `sigaction` is valid: no flags and an empty mask.
            let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
            action.sa_sigaction = handler as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART;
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
struct TerminalGuard {
    saved: Option<libc::termios>,
}

impl TerminalGuard {
    fn capture() -> Self {
        // SAFETY: these calls only read process state and write `settings`.
        let saved = unsafe {
            let mut settings = std::mem::zeroed();
            let foreground = libc::tcgetpgrp(libc::STDIN_FILENO) == libc::getpgrp();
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
