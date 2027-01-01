//! Runs `bat` with redirected streams or on a pseudo-terminal, always with a time limit.

// Each test file uses its own part of these helpers.
#![allow(dead_code)]

use std::fs;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub fn bat(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bat"));
    command.args(args);
    command
}

/// A started process that is killed when a test ends early.
pub struct Running(pub Child);

impl Running {
    pub fn pid(&self) -> i32 {
        self.0.id() as i32
    }

    pub fn signal(&self, signal: i32) {
        assert_eq!(
            unsafe { libc::kill(self.pid(), signal) },
            0,
            "signal {signal}"
        );
    }

    pub fn wait(&mut self) -> ExitStatus {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = self.0.try_wait().expect("check status") {
                return status;
            }
            assert!(Instant::now() < deadline, "process did not exit");
            thread::sleep(POLL_INTERVAL);
        }
    }

    pub fn exit_code(&mut self) -> Option<i32> {
        self.wait().code()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // Failing here only means that the process has ended already.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub struct Output {
    pub status: i32,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

fn read_in_background(mut source: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        source.read_to_end(&mut bytes).expect("read stream");
        let _ = sender.send(bytes);
    });
    receiver
}

/// Runs a command with pipes for all streams, feeding `input` to it.
pub fn run_piped(mut command: Command, input: Vec<u8>) -> Output {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut stdin = process.0.stdin.take().unwrap();
    // The command may exit without reading everything.
    thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let stdout = read_in_background(process.0.stdout.take().unwrap());
    let stderr = read_in_background(process.0.stderr.take().unwrap());
    let status = process.exit_code().expect("ended by a signal");
    let stdout = stdout.recv_timeout(TIMEOUT).expect("standard output");
    let stderr = stderr.recv_timeout(TIMEOUT).expect("standard error");
    Output {
        status,
        stdout,
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    }
}

/// A pseudo-terminal of which the test plays the emulator.
pub struct Terminal {
    master: fs::File,
    slave: fs::File,
    output: Vec<u8>,
}

impl Terminal {
    pub fn open() -> Self {
        let fd = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_NONBLOCK) };
        assert!(
            fd >= 0,
            "open terminal: {}",
            std::io::Error::last_os_error()
        );
        let master = unsafe { fs::File::from_raw_fd(fd) };
        assert_eq!(unsafe { libc::grantpt(fd) }, 0, "grant terminal");
        assert_eq!(unsafe { libc::unlockpt(fd) }, 0, "unlock terminal");
        let mut name = [0; 128];
        assert_eq!(
            unsafe { libc::ptsname_r(fd, name.as_mut_ptr(), name.len()) },
            0
        );
        let path = unsafe { std::ffi::CStr::from_ptr(name.as_ptr()) };
        let slave = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path.to_str().expect("terminal path"))
            .expect("open terminal");
        Self {
            master,
            slave,
            output: Vec::new(),
        }
    }

    /// Starts a command as a terminal emulator does: with this as controlling terminal.
    pub fn start(&self, command: Command) -> Running {
        self.start_with_stdin(command, self.slave.try_clone().expect("share terminal"))
    }

    pub fn start_with_stdin(&self, mut command: Command, stdin: impl Into<Stdio>) -> Running {
        let share = || self.slave.try_clone().expect("share terminal");
        command.stdin(stdin).stdout(share()).stderr(share());
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(1, libc::TIOCSCTTY, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Running(command.spawn().expect("start on terminal"))
    }

    pub fn type_keys(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).expect("type");
    }

    /// Waits for text and forgets everything up to and including it.
    pub fn expect(&mut self, needle: &str) {
        let _ = self.expect_capture(needle);
    }

    /// Captures terminal output through the requested text.
    pub fn expect_capture(&mut self, needle: &str) -> String {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let found = self
                .output
                .windows(needle.len())
                .position(|w| w == needle.as_bytes());
            if let Some(start) = found {
                let bytes = self
                    .output
                    .drain(..start + needle.len())
                    .collect::<Vec<_>>();
                return String::from_utf8_lossy(&bytes).into_owned();
            }
            let mut buffer = [0; 4096];
            match self.master.read(&mut buffer) {
                Ok(count) => self.output.extend_from_slice(&buffer[..count]),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(POLL_INTERVAL);
                }
                Err(error) => panic!("read terminal: {error}"),
            }
            assert!(
                Instant::now() < deadline,
                "no {needle:?} in {:?}",
                String::from_utf8_lossy(&self.output)
            );
        }
    }

    /// Everything the terminal has shown since the last `expect`.
    pub fn unread(&mut self) -> String {
        let mut buffer = [0; 4096];
        while let Ok(count) = self.master.read(&mut buffer) {
            if count == 0 {
                break;
            }
            self.output.extend_from_slice(&buffer[..count]);
        }
        String::from_utf8_lossy(&std::mem::take(&mut self.output)).into_owned()
    }

    /// The settings that a command could leave changed, in a comparable form.
    pub fn settings(&self) -> String {
        let mut settings: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::tcgetattr(self.slave.as_raw_fd(), &mut settings) },
            0
        );
        format!(
            "{} {} {} {} {:?}",
            settings.c_iflag, settings.c_oflag, settings.c_cflag, settings.c_lflag, settings.c_cc
        )
    }

    pub fn set_size(&self, rows: u16, columns: u16) {
        let size = libc::winsize {
            ws_row: rows,
            ws_col: columns,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        assert_eq!(
            unsafe { libc::ioctl(self.slave.as_raw_fd(), libc::TIOCSWINSZ, &size) },
            0
        );
    }
}
