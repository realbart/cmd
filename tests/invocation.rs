//! The command forms of `bat`, its streams and its exit status.

mod common;

use common::{bat, run_piped, Running};
use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn command_runs_as_a_direct_child_of_bat() {
    let mut command = bat(&["-c", "echo $PPID; sleep 1"]);
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut line = String::new();
    BufReader::new(process.0.stdout.take().unwrap()).read_line(&mut line).unwrap();
    assert_eq!(line.trim(), process.pid().to_string());
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn redirected_streams_pass_through_unchanged() {
    let binary: Vec<u8> = (0..=255u8).cycle().take(4 * 1024 * 1024).collect();
    let output = run_piped(bat(&["-c", "cat"]), binary.clone());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(output.stdout == binary, "got {} bytes", output.stdout.len());

    let output = run_piped(bat(&["-c", "echo out; echo err >&2; exit 5"]), Vec::new());
    assert_eq!(output.status, 5);
    assert_eq!((output.stdout.as_slice(), output.stderr.as_str()), (&b"out\n"[..], "err\n"));

    // Without a command the shell reads its commands from standard input.
    let output = run_piped(bat(&[]), b"echo from-stdin\nexit 3\n".to_vec());
    assert_eq!((output.status, output.stdout.as_slice()), (3, &b"from-stdin\n"[..]));
}

#[test]
fn command_forms_run_the_command_and_exit_or_stay() {
    let output = run_piped(bat(&["-k", "cd /tmp; export X=kept"]), b"echo $X $PWD\nexit 4\n".to_vec());
    assert_eq!((output.status, output.stdout.as_slice()), (4, &b"kept /tmp\n"[..]));

    // `bat` has Unix-style options only: these are paths, not options.
    for word in ["/c", "/k", "/?", "-C"] {
        let output = run_piped(bat(&[word, "echo ran"]), Vec::new());
        assert_eq!((output.status, output.stdout.as_slice()), (127, &b""[..]), "{word}");
    }
}

#[test]
fn arguments_directory_and_environment_are_kept() {
    let directory = std::fs::canonicalize(std::env::temp_dir()).unwrap();
    let mut command = bat(&["-c", "pwd; echo \"$FORWARDED\"; printf '<%s>' \"$@\""]);
    command
        .args(["arg with space", "", "*", "--help"])
        .env("FORWARDED", "from the caller")
        .current_dir(&directory);
    let output = run_piped(command, Vec::new());
    let expected = format!(
        "{}\nfrom the caller\n<arg with space><><*><--help>",
        directory.display()
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = run_piped(bat(&["printf", "%s|", "a b", "-n"]), Vec::new());
    assert_eq!(output.stdout, b"a b|-n|");
}

#[test]
fn mount_options_come_before_the_command_and_must_be_valid() {
    let output = run_piped(bat(&["-m", "c=/tmp", "-m", "d=/", "-c", "echo ran"]), Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"ran\n"[..]), "{}", output.stderr);

    for arguments in [&["-m", "c=relative", "-c", "echo ran"][..], &["-m"]] {
        let output = run_piped(bat(arguments), Vec::new());
        assert_eq!((output.status, output.stdout.as_slice()), (127, &b""[..]), "{arguments:?}");
        assert!(output.stderr.contains("-m"), "{}", output.stderr);
    }
}

#[test]
fn help_and_version_explain_bat() {
    for option in ["--help", "-h"] {
        let output = run_piped(bat(&[option]), Vec::new());
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status, 0, "{option}");
        for form in ["-c ", "-k ", "-m ", "--help", "--version"] {
            assert!(text.contains(form), "{option} does not explain {form:?}: {text}");
        }
        assert!(!text.to_lowercase().contains("daemon"), "{text}");
    }
    let output = run_piped(bat(&["--version"]), Vec::new());
    let version = std::str::from_utf8(&output.stdout).unwrap().trim();
    let parts: Vec<_> = version.strip_prefix("bat ").unwrap().split('.').collect();
    assert_eq!(parts.len(), 4, "{version}");
    assert!(parts.iter().all(|part| part.parse::<u64>().is_ok()), "{version}");
}

#[cfg(target_os = "linux")]
#[test]
fn help_and_version_report_output_errors() {
    use std::io::Read;

    for option in ["--help", "--version"] {
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
        let mut command = bat(&[option]);
        command.stdin(Stdio::null()).stdout(Stdio::from(full)).stderr(Stdio::piped());
        let mut process = Running(command.spawn().expect("start bat"));
        assert_ne!(process.exit_code(), Some(0), "{option}");
        let mut error = String::new();
        process.0.stderr.take().unwrap().read_to_string(&mut error).unwrap();
        assert!(error.contains("output"), "{option}: {error}");
    }
}

#[test]
fn help_and_version_allow_a_closed_output_pipe() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    for option in ["--help", "--version"] {
        let (reader, writer) = UnixStream::pair().unwrap();
        drop(reader);
        let mut command = bat(&[option]);
        command.stdin(Stdio::null()).stdout(Stdio::from(OwnedFd::from(writer)));
        let mut process = Running(command.spawn().expect("start bat"));
        assert_eq!(process.exit_code(), Some(0), "{option}");
    }
}

#[test]
fn command_ended_by_a_signal_gives_128_plus_its_number() {
    for (script, expected) in [("kill -TERM $$", 143), ("kill -KILL $$", 137)] {
        let output = run_piped(bat(&["-c", script]), Vec::new());
        assert_eq!((output.status, output.stderr.as_str()), (expected, ""), "{script}");
    }
}

/// Starts a command that reports its PID and then runs for a long time.
fn start_long_command(script: &str) -> (Running, i32) {
    let mut command = bat(&["-c", script]);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut line = String::new();
    // Dropping the reader afterwards closes the output pipe.
    BufReader::new(process.0.stdout.take().unwrap()).read_line(&mut line).unwrap();
    let pid = line.trim().parse().expect("command PID");
    (process, pid)
}

fn wait_for_process_end(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(10);
    // A zombie has ended; it only awaits reaping by whoever adopted it.
    while std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|stat| !stat.contains(") Z "))
    {
        assert!(Instant::now() < deadline, "command {pid} did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn ending_bat_ends_its_command() {
    for (signal, expected) in [(libc::SIGHUP, 129), (libc::SIGTERM, 143)] {
        let (mut process, command) = start_long_command("echo $$; exec sleep 30");
        process.signal(signal);
        assert_eq!(process.exit_code(), Some(expected));
        wait_for_process_end(command);
    }
}

#[test]
fn closed_output_pipe_ends_the_command() {
    let (mut process, command) = start_long_command("echo $$; exec yes");
    assert_eq!(process.exit_code(), Some(128 + libc::SIGPIPE));
    wait_for_process_end(command);
}
