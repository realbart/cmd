//! Shared foundation for bat; the client and server are not implemented yet.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub mod terminal_modes;

/// Parses the daemon's startup idle timeout in seconds.
pub fn parse_idle_timeout(value: Option<&std::ffi::OsStr>) -> Result<Duration, String> {
    let Some(value) = value else {
        return Ok(Duration::from_secs(3600));
    };
    let value = value
        .to_str()
        .ok_or("BAT_IDLE_TIMEOUT_SECS must be ASCII decimal seconds")?;
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("BAT_IDLE_TIMEOUT_SECS must be ASCII decimal seconds from 0 to 604800".into());
    }
    let seconds = value
        .parse::<u64>()
        .map_err(|_| "BAT_IDLE_TIMEOUT_SECS must be between 0 and 604800 seconds")?;
    if seconds > 604800 {
        return Err("BAT_IDLE_TIMEOUT_SECS must be between 0 and 604800 seconds".into());
    }
    Ok(Duration::from_secs(seconds))
}

/// Returns true if the BAT_DEBUG environment variable is set to "1" or "true".
pub fn is_debug_enabled() -> bool {
    match std::env::var_os("BAT_DEBUG") {
        Some(v) => v == "1" || v == "true",
        None => false,
    }
}

#[cfg(unix)]
use std::os::unix::process::CommandExt;

#[cfg(unix)]
extern "C" {
    pub fn kill(pid: i32, sig: i32) -> i32;
    pub fn setpgid(pid: i32, pgid: i32) -> i32;
    pub fn getsockopt(
        sockfd: i32,
        level: i32,
        optname: i32,
        optval: *mut std::ffi::c_void,
        optlen: *mut u32,
    ) -> i32;
    pub fn ioctl(fd: i32, request: UnsignedLong, ...) -> i32;
    pub fn sigaction(sig: i32, act: *const SigAction, oact: *mut SigAction) -> i32;
    pub fn pipe(pipefd: *mut i32) -> i32;
    pub fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    pub fn poll(fds: *mut pollfd, nfds: usize, timeout: i32) -> i32;
    pub fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    pub fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
    pub fn setsid() -> i32;
    pub fn posix_openpt(flags: i32) -> i32;
    pub fn grantpt(fd: i32) -> i32;
    pub fn unlockpt(fd: i32) -> i32;
    pub fn ptsname(fd: i32) -> *const i8;
    pub fn isatty(fd: i32) -> i32;
}

#[cfg(unix)]
pub const O_RDWR: i32 = 2;
#[cfg(unix)]
pub const O_NOCTTY: i32 = 256;

#[cfg(unix)]
pub const TIOCSCTTY: UnsignedLong = 0x540E;

#[repr(C)]
#[cfg(unix)]
#[derive(Debug, Clone, Copy)]
pub struct Termios {
    pub c_iflag: u32,
    pub c_oflag: u32,
    pub c_cflag: u32,
    pub c_lflag: u32,
    pub c_line: u8,
    pub c_cc: [u8; 32],
    pub c_ispeed: u32,
    pub c_ospeed: u32,
}

#[cfg(unix)]
pub const TCSANOW: i32 = 0;

#[cfg(unix)]
pub const IGNBRK: u32 = 0o000001;
#[cfg(unix)]
pub const BRKINT: u32 = 0o000002;
#[cfg(unix)]
pub const PARMRK: u32 = 0o000010;
#[cfg(unix)]
pub const ISTRIP: u32 = 0o000040;
#[cfg(unix)]
pub const INLCR: u32 = 0o000100;
#[cfg(unix)]
pub const IGNCR: u32 = 0o000200;
#[cfg(unix)]
pub const ICRNL: u32 = 0o000400;
#[cfg(unix)]
pub const IXON: u32 = 0o002000;
#[cfg(unix)]
pub const OPOST: u32 = 0o000001;
#[cfg(unix)]
pub const ECHO: u32 = 0o000010;
#[cfg(unix)]
pub const ECHONL: u32 = 0o000100;
#[cfg(unix)]
pub const ICANON: u32 = 0o000002;
#[cfg(unix)]
pub const ISIG: u32 = 0o000001;
#[cfg(unix)]
pub const IEXTEN: u32 = 0o100000;
#[cfg(unix)]
pub const CSIZE: u32 = 0o000060;
#[cfg(unix)]
pub const PARENB: u32 = 0o000400;
#[cfg(unix)]
pub const CS8: u32 = 0o000060;
#[cfg(unix)]
pub const VMIN: usize = 6;
#[cfg(unix)]
pub const VTIME: usize = 5;

#[repr(C)]
#[cfg(unix)]
pub struct pollfd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

#[cfg(unix)]
pub const POLLIN: i16 = 0x001;

#[repr(C)]
#[cfg(unix)]
pub struct SigAction {
    pub sa_handler: Option<extern "C" fn(i32)>,
    pub sa_mask: [u64; 16], // Simplified mask
    pub sa_flags: i32,
    pub sa_restorer: Option<extern "C" fn()>,
}

#[cfg(unix)]
pub const SIGWINCH: i32 = 28;
#[cfg(unix)]
pub const F_SETFL: i32 = 4;
#[cfg(unix)]
pub const O_NONBLOCK: i32 = 2048;

#[cfg(target_pointer_width = "64")]
type UnsignedLong = u64;
#[cfg(target_pointer_width = "32")]
type UnsignedLong = u32;

#[cfg(unix)]
const TIOCGWINSZ: UnsignedLong = 0x5413;
#[cfg(unix)]
const TIOCSWINSZ: UnsignedLong = 0x5414;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    pub rows: u16,
    pub cols: u16,
    pub xpixel: u16,
    pub ypixel: u16,
}

/// Returns the terminal size for a given file descriptor.
pub fn get_terminal_size(fd: i32) -> Result<TerminalSize, String> {
    let mut ws = TerminalSize {
        rows: 0,
        cols: 0,
        xpixel: 0,
        ypixel: 0,
    };
    let res = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws) };
    if res != 0 {
        return Err(format!(
            "ioctl(TIOCGWINSZ) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(ws)
}

/// Sets the terminal size for a given file descriptor.
pub fn set_terminal_size(fd: i32, size: &TerminalSize) -> Result<(), String> {
    let res = unsafe { ioctl(fd, TIOCSWINSZ, size) };
    if res != 0 {
        return Err(format!(
            "ioctl(TIOCSWINSZ) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

#[cfg(unix)]
const SOL_SOCKET: i32 = 1;
#[cfg(unix)]
const SO_PEERCRED: i32 = 17;

#[repr(C)]
#[cfg(unix)]
#[derive(Debug, Clone, Copy)]
struct ucred {
    pid: i32,
    uid: u32,
    gid: u32,
}

/// Peer credentials for a Unix Domain Socket connection.
#[derive(Debug, Clone, Copy)]
pub struct PeerCredentials {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

/// Returns the peer credentials for a given UnixStream.
pub fn get_peer_credentials(stream: &UnixStream) -> Result<PeerCredentials, String> {
    let mut cred = ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut len = std::mem::size_of::<ucred>() as u32;

    let res = unsafe {
        getsockopt(
            stream.as_raw_fd(),
            SOL_SOCKET,
            SO_PEERCRED,
            &mut cred as *mut _ as *mut _,
            &mut len,
        )
    };

    if res != 0 {
        return Err(format!(
            "getsockopt(SO_PEERCRED) failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    Ok(PeerCredentials {
        pid: cred.pid,
        uid: cred.uid,
        gid: cred.gid,
    })
}

/// Returns true if the peer is the same user as the current process.
pub fn is_peer_authorized(stream: &UnixStream) -> Result<bool, String> {
    let cred = get_peer_credentials(stream)?;
    let my_uid = unsafe { libc::getuid() };
    Ok(cred.uid == my_uid)
}

#[cfg(unix)]
const SIGTERM: i32 = 15;
#[cfg(unix)]
const SIGKILL: i32 = 9;

/// Returns the path to the Unix Domain Socket endpoint for the current user.
///
/// Discovery priority:
/// 1. BAT_RUNTIME_DIR environment variable
/// 2. XDG_RUNTIME_DIR/bat/batd.sock
/// 3. /tmp/bat-run-UID/batd.sock
pub fn get_endpoint_path() -> Result<PathBuf, String> {
    Ok(get_endpoint_path_in(&get_runtime_dir()?))
}

/// Returns the endpoint path within a specific runtime directory.
pub fn get_endpoint_path_in(runtime_dir: &Path) -> PathBuf {
    runtime_dir.join("batd.sock")
}

/// Returns the runtime directory for the current user.
pub fn get_runtime_dir() -> Result<PathBuf, String> {
    let uid = unsafe { libc::getuid() };
    let runtime_dir = std::env::var("BAT_RUNTIME_DIR")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("bat")))
        .unwrap_or_else(|_| PathBuf::from(format!("/tmp/bat-run-{}/bat", uid)));

    ensure_dir_isolated(&runtime_dir)?;
    Ok(runtime_dir)
}

fn ensure_dir_isolated(path: &Path) -> Result<(), String> {
    if !path.exists() {
        std::fs::create_dir_all(path).map_err(|e| format!("Failed to create directory {:?}: {}", path, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
                .map_err(|e| format!("Failed to set permissions on {:?}: {}", path, e))?;
        }
    }
    Ok(())
}

/// Returns the configuration directory for the current user.
pub fn get_config_dir() -> Result<PathBuf, String> {
    let mut dir = std::env::var("BAT_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|_| {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .map_err(|_| "Could not determine config directory (HOME not set?)".to_string())?;

    dir.push("bat");
    Ok(dir)
}

#[cfg(unix)]
mod libc {
    extern "C" {
        pub fn getuid() -> u32;
    }
}

/// Maximum allowed size for a single protocol frame (1MB).
pub const MAX_FRAME_SIZE: usize = 1024 * 1024;

/// A single protocol frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: u8,
    pub payload: Vec<u8>,
}

pub const FRAME_KIND_DATA: u8 = 0;
pub const FRAME_KIND_CONTROL: u8 = 1;
/// Standard error of a command when it does not go to the terminal.
pub const FRAME_KIND_STDERR: u8 = 2;

impl Frame {
    pub fn new(kind: u8, payload: Vec<u8>) -> Self {
        Self { kind, payload }
    }
}

/// Reads a length-prefixed frame from the reader.
///
/// The frame is prefixed by a 4-byte big-endian length, then a 1-byte kind.
pub fn read_frame<R: Read>(reader: &mut R) -> Result<Frame, String> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).map_err(|e| format!("Failed to read frame length: {}", e))?;
    let len = u32::from_be_bytes(len_buf) as usize;

    if len == 0 {
        return Err("Empty frame".to_string());
    }
    if len > MAX_FRAME_SIZE {
        return Err(format!("Frame size {} exceeds maximum {}", len, MAX_FRAME_SIZE));
    }

    let mut kind_buf = [0u8; 1];
    reader.read_exact(&mut kind_buf).map_err(|e| format!("Failed to read frame kind: {}", e))?;
    let kind = kind_buf[0];

    let mut payload = vec![0u8; len - 1];
    reader.read_exact(&mut payload).map_err(|e| format!("Failed to read frame payload: {}", e))?;
    
    Ok(Frame { kind, payload })
}

/// Writes a length-prefixed frame to the writer.
pub fn write_frame<W: Write>(writer: &mut W, frame: &Frame) -> Result<(), String> {
    let len = frame.payload.len() + 1;
    if len > MAX_FRAME_SIZE {
        return Err(format!("Frame size {} exceeds maximum {}", len, MAX_FRAME_SIZE));
    }

    let len_buf = (len as u32).to_be_bytes();
    writer.write_all(&len_buf).map_err(|e| format!("Failed to write frame length: {}", e))?;
    writer.write_all(&[frame.kind]).map_err(|e| format!("Failed to write frame kind: {}", e))?;
    writer.write_all(&frame.payload).map_err(|e| format!("Failed to write frame payload: {}", e))?;
    writer.flush().map_err(|e| format!("Failed to flush writer: {}", e))?;
    
    Ok(())
}

/// Captured output from a process for diagnostic purposes.
#[derive(Debug, Default, Clone)]
pub struct ProcessDiagnostics {
    pub stdout: String,
    pub stderr: String,
}

impl ProcessDiagnostics {
    pub fn format(&self) -> String {
        let mut out = String::new();
        if !self.stdout.is_empty() {
            out.push_str("\n--- STDOUT ---\n");
            out.push_str(&self.stdout);
        }
        if !self.stderr.is_empty() {
            out.push_str("\n--- STDERR ---\n");
            out.push_str(&self.stderr);
        }
        out
    }
}

/// A guard that ensures a child process (and its process group on Unix)
/// is killed and reaped when dropped.
pub struct ChildGuard {
    child: Option<Child>,
    cleanup_timeout: Duration,
}

impl ChildGuard {
    pub fn new(child: Child, cleanup_timeout: Duration) -> Self {
        Self {
            child: Some(child),
            cleanup_timeout,
        }
    }

    pub fn child(&self) -> &Child {
        self.child.as_ref().unwrap()
    }

    pub fn child_mut(&mut self) -> &mut Child {
        self.child.as_mut().unwrap()
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            #[cfg(unix)]
            {
                let pgid = child.id() as i32;
                // Send SIGTERM to the process group
                unsafe {
                    kill(-pgid, SIGTERM);
                }

                let start = Instant::now();
                loop {
                    match child.try_wait() {
                        Ok(Some(_)) => return,
                        Ok(None) => {
                            if start.elapsed() >= self.cleanup_timeout {
                                break;
                            }
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
                // Timeout reached or error, send SIGKILL to the group
                unsafe {
                    kill(-pgid, SIGKILL);
                }
                let _ = child.wait();
            }
            #[cfg(not(unix))]
            {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

/// Spawns a command in a new process group and returns a ChildGuard.
pub fn spawn_with_pgid(mut command: Command) -> Result<ChildGuard, String> {
    #[cfg(unix)]
    unsafe {
        command.pre_exec(|| {
            setpgid(0, 0);
            Ok(())
        });
    }
    let child = command.spawn().map_err(|e| format!("Failed to spawn: {}", e))?;
    Ok(ChildGuard::new(child, Duration::from_secs(2)))
}

/// Wait for a specific string to appear in the stdout of a child process.
///
/// Returns an error if the sentinel is not found within the timeout,
/// or if the process exits before sending the sentinel.
///
/// On Unix, the process is spawned in its own process group to allow
/// reaping the entire process tree.
pub fn spawn_and_wait_for_ready(
    mut command: Command,
    sentinel: &str,
    timeout: Duration,
) -> Result<ChildGuard, String> {
    #[cfg(unix)]
    unsafe {
        command.pre_exec(|| {
            setpgid(0, 0);
            Ok(())
        });
    }

    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|e| format!("Failed to spawn process: {}", e))?;
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;

    let (tx, rx) = mpsc::channel();
    let sentinel_clone = sentinel.to_string();

    let diagnostics = Arc::new(Mutex::new(ProcessDiagnostics::default()));

    let diag_stdout = Arc::clone(&diagnostics);
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        let mut sent_ready = false;
        for line in reader.lines() {
            match line {
                Ok(l) => {
                    {
                        let mut d = diag_stdout.lock().unwrap();
                        if d.stdout.len() < 4096 {
                            d.stdout.push_str(&l);
                            d.stdout.push('\n');
                        }
                    }
                    if !sent_ready && l.contains(&sentinel_clone) {
                        let _ = tx.send(Ok(()));
                        sent_ready = true;
                    }
                }
                Err(e) => {
                    if !sent_ready {
                        let _ = tx.send(Err(format!("Error reading stdout: {}", e)));
                    }
                    return;
                }
            }
        }
        if !sent_ready {
            let _ = tx.send(Err("Process exited without sending readiness signal".to_string()));
        }
    });

    let diag_stderr = Arc::clone(&diagnostics);
    thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines() {
            if let Ok(l) = line {
                let mut d = diag_stderr.lock().unwrap();
                if d.stderr.len() < 4096 {
                    d.stderr.push_str(&l);
                    d.stderr.push('\n');
                }
            }
        }
    });

    match rx.recv_timeout(timeout) {
        Ok(Ok(())) => Ok(ChildGuard::new(child, Duration::from_secs(2))),
        Ok(Err(e)) => {
            drop(ChildGuard::new(child, Duration::from_secs(2)));
            let diag = diagnostics.lock().unwrap();
            Err(format!("{}{}", e, diag.format()))
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            drop(ChildGuard::new(child, Duration::from_secs(2)));
            let diag = diagnostics.lock().unwrap();
            Err(format!(
                "Timed out waiting for readiness signal '{}' after {:?}{}",
                sentinel,
                timeout,
                diag.format()
            ))
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            drop(ChildGuard::new(child, Duration::from_secs(2)));
            let diag = diagnostics.lock().unwrap();
            Err(format!(
                "Readiness thread disconnected prematurely{}",
                diag.format()
            ))
        }
    }
}
