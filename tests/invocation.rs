//! The command forms of `bat`, its streams and its exit status.

mod common;

use common::{bat, run_piped, Running};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn command_runs_as_a_direct_child_of_bat() {
    let mut command = bat(&["-c", "sh -c \"echo $PPID; sleep 1\""]);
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

    let output = run_piped(
        bat(&["-c", "sh -c \"echo out; echo err >&2; exit 5\""]),
        Vec::new(),
    );
    assert_eq!(output.status, 5);
    assert_eq!((output.stdout.as_slice(), output.stderr.as_str()), (&b"out\n"[..], "err\n"));

    // Without a command the interpreter reads its commands from standard input.
    let output = run_piped(bat(&[]), b"echo from-stdin\nexit 3\n".to_vec());
    assert_eq!((output.status, output.stdout.as_slice()), (3, &b"from-stdin\n"[..]));
}

#[test]
fn command_forms_run_the_command_and_exit_or_stay() {
    let output = run_piped(
        bat(&["-k", "cd /tmp\nset X=kept"]),
        b"echo %X% %CD%\nexit 4\n".to_vec(),
    );
    assert_eq!((output.status, output.stdout.as_slice()), (4, &b"kept A:\\tmp\n"[..]));

    // `bat` has Unix-style options only: these are paths, not options.
    for word in ["/c", "/k", "/?", "-C"] {
        let output = run_piped(bat(&[word, "echo ran"]), Vec::new());
        assert_eq!((output.status, output.stdout.as_slice()), (127, &b""[..]), "{word}");
    }
}

#[test]
fn command_forms_use_the_interpreter_and_compose_extra_arguments() {
    let output = run_piped(
        bat(&[
            "-c",
            "set Greeting=from-bat\necho [%greeting%]\nfalse && echo skipped || echo recovered\n/usr/bin/printf \"<%s>\"",
            "two words",
            "",
            "x&y",
            "x|y",
        ]),
        Vec::new(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"[from-bat]\nrecovered\n<two words><><x&y><x|y>");
}

#[test]
fn keep_command_retains_interpreter_state_and_exit_ends_it() {
    let output = run_piped(
        bat(&["-k", "cd /tmp\nset Greeting=kept"]),
        b"echo %Greeting% %CD%\nexit 4\necho skipped\n".to_vec(),
    );
    assert_eq!((output.status, output.stdout.as_slice()), (4, &b"kept A:\\tmp\n"[..]));

    let output = run_piped(bat(&["-k", "exit 7"]), b"echo skipped\n".to_vec());
    assert_eq!((output.status, output.stdout.as_slice()), (7, &b""[..]));
}

#[test]
fn quiet_starts_the_session_with_echo_off() {
    let off: &[u8] = b"ECHO is off.\n";
    let cases: &[(&[&str], &[u8], &[u8])] = &[
        (&["-q", "-c", "echo"], b"", off),
        (&["--quiet", "-c", "echo"], b"", off),
        (&["-m", "c=/tmp", "-q", "-c", "echo"], b"", off),
        (&["-q", "-m", "c=/tmp", "-c", "echo"], b"", off),
        (&["-q", "-k", "echo"], b"echo\n", b"ECHO is off.\nECHO is off.\n"),
        (&["-q"], b"echo\n", off),
    ];
    for (arguments, input, expected) in cases {
        let output = run_piped(bat(arguments), input.to_vec());
        assert_eq!(output.status, 0, "{arguments:?}: {}", output.stderr);
        assert_eq!(output.stdout, *expected, "{arguments:?}");
    }

    // Without -q a session starts with echo on.
    let output = run_piped(bat(&["-c", "echo"]), Vec::new());
    assert_eq!(output.stdout, b"ECHO is on.\n");

    // The session can switch echo on again.
    let output = run_piped(bat(&["-q", "-c", "echo on\necho"]), Vec::new());
    assert_eq!(output.stdout, b"ECHO is on.\n");
}

#[test]
fn quiet_is_refused_with_a_program() {
    let output = run_piped(bat(&["-q", "/usr/bin/printf", "x"]), Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (127, &b""[..]), "{}", output.stderr);
    assert!(output.stderr.contains("-q"), "{}", output.stderr);
}

#[test]
fn delayed_expansion_is_off_until_asked_for() {
    let text = "set v=old\nset v=new& echo [%v%] [!v!]";
    let output = run_piped(bat(&["-c", text]), Vec::new());
    assert_eq!(output.stdout, b"[old] [!v!]\n", "{}", output.stderr);

    for option in ["--delayed-expansion", "--delayed-expansion=on"] {
        let output = run_piped(bat(&[option, "-c", text]), Vec::new());
        assert_eq!(output.stdout, b"[old] [new]\n", "{option}: {}", output.stderr);
    }
    let output = run_piped(bat(&["--delayed-expansion=off", "-c", text]), Vec::new());
    assert_eq!(output.stdout, b"[old] [!v!]\n");

    // It applies at the prompt and with -k as well, and combines with other options.
    let output = run_piped(
        bat(&["-q", "--delayed-expansion", "-k", "set v=1"]),
        b"set v=2& echo !v!\nexit\n".to_vec(),
    );
    assert_eq!(output.stdout, b"2\n", "{}", output.stderr);
}

#[test]
fn setlocal_and_endlocal_have_no_effect_outside_batch_files() {
    let output = run_piped(
        bat(&["-c", "set v=1\nsetlocal\nset v=2\nendlocal\nset v\necho %errorlevel%"]),
        Vec::new(),
    );
    assert_eq!(output.stdout, b"v=2\n0\n", "{}", output.stderr);
    assert!(output.stderr.is_empty(), "{}", output.stderr);

    // The delayed expansion arguments change nothing either, in either direction.
    let off = "setlocal enabledelayedexpansion\nset v=1& echo [!v!]";
    let output = run_piped(bat(&["-c", off]), Vec::new());
    assert_eq!(output.stdout, b"[!v!]\n", "{}", output.stderr);
    let on = "setlocal disabledelayedexpansion\nset v=1& echo [!v!]";
    let output = run_piped(bat(&["--delayed-expansion", "-c", on]), Vec::new());
    assert_eq!(output.stdout, b"[1]\n", "{}", output.stderr);

    // The names ignore case.
    let output = run_piped(bat(&["-c", "SetLocal\nENDLOCAL\necho done"]), Vec::new());
    assert_eq!(output.stdout, b"done\n", "{}", output.stderr);
}

#[test]
fn delayed_expansion_rejects_a_bad_value_and_a_program() {
    for arguments in [
        &["--delayed-expansion=maybe", "-c", "echo"][..],
        &["--delayed-expansion=", "-c", "echo"][..],
        &["--delayed-expansion", "/usr/bin/printf", "x"][..],
    ] {
        let output = run_piped(bat(arguments), Vec::new());
        assert_eq!((output.status, output.stdout.as_slice()), (127, &b""[..]), "{arguments:?}");
        assert!(output.stderr.contains("--delayed-expansion"), "{}", output.stderr);
    }
}

#[test]
fn command_text_handles_empty_incomplete_and_large_exit_status() {
    let output = run_piped(bat(&["-c", ""]), b"echo skipped\n".to_vec());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b""[..]));

    let output = run_piped(bat(&["-c", "("]), b"echo skipped\n".to_vec());
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.contains("not complete"), "{}", output.stderr);

    let output = run_piped(bat(&["-c", "exit 9009"]), Vec::new());
    assert_eq!(output.status, 9009u16 as u8 as i32);
}

#[test]
fn command_text_rejects_an_extra_argument_containing_a_quote() {
    let output = run_piped(bat(&["-c", "/usr/bin/printf '<%s>'", "two words", "bad\"arg"]), Vec::new());
    assert_ne!(output.status, 0);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.to_lowercase().contains("quote"), "{}", output.stderr);
}

#[test]
fn arguments_directory_and_environment_are_kept() {
    let directory = std::fs::canonicalize(std::env::temp_dir()).unwrap();
    let mut command = bat(&["-c", "pwd\necho %FORWARDED%\nprintf \"<%s>\""]);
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

    let output = run_piped(bat(&["-c", "printf \"<%s><%s>\"", "a b", "-n"]), Vec::new());
    assert_eq!(output.stdout, b"<a b><-n>");
}

#[test]
fn command_forms_preserve_native_path_entries() {
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    let inherited = OsString::from_vec(b"/invalid-\xff:/usr/bin::/bin".to_vec());
    let native_path = [dos.as_os_str().as_encoded_bytes(), b":/invalid-\xff:/usr/bin::/bin\n"].concat();
    let cases: &[(&[&str], &[u8], usize)] = &[
        (&["-c", "/usr/bin/printenv PATH"], b"", 1),
        (
            &["-k", "/usr/bin/printenv PATH"],
            b"/usr/bin/printenv PATH\nexit\n",
            2,
        ),
    ];
    for (arguments, input, repetitions) in cases {
        let mut command = bat(arguments);
        command.env("PATH", &inherited);
        let output = run_piped(command, input.to_vec());
        assert_eq!(output.status, 0, "{arguments:?}: {}", output.stderr);
        assert_eq!(output.stdout, native_path.repeat(*repetitions), "{arguments:?}: {}", output.stderr);
    }

    let inherited = format!("/usr/bin:{}", dos.display());
    for option in ["-c", "-k"] {
        let mut command = bat(&[option, "/usr/bin/printenv PATH"]);
        command.env("PATH", &inherited);
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(output.stdout, format!("{inherited}\n").as_bytes(), "{option}");

        let mut command = bat(&[option, "/usr/bin/printenv PATH"]);
        command.env("PATH", "");
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(output.stdout, format!("{}:\n", dos.display()).as_bytes(), "{option}");
    }
}

#[test]
fn command_run_receives_session_path_and_home() {
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    let mut command = bat(&["-c", "/usr/bin/printenv PATH HOMEDRIVE HOMEPATH USERPROFILE"]);
    command.env_remove("PATH").env("HOME", "/tmp").env("USERPROFILE", "inherited");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        output.stdout,
        format!("{}\nA:\n\\tmp\n/tmp\n", dos.display()).as_bytes(),
        "{}",
        output.stderr
    );
}

#[test]
fn keep_command_applies_session_path_before_continuing() {
    for (setup, following, expected) in [
        ("set PATH=A:\\usr\\bin", "/usr/bin/printenv PATH", "/usr/bin\n"),
        ("set PATH=", "echo [%PATH%]", "[%PATH%]\n"),
    ] {
        let mut command = bat(&["-k", setup]);
        command.env_remove("PATH");
        let output = run_piped(command, format!("{following}\nexit 0\n").into_bytes());
        assert_eq!(output.status, 0, "{}", output.stderr);
        assert_eq!(output.stdout, expected.as_bytes());
    }
}

#[test]
fn direct_program_preserves_native_variable_names_without_a_shell() {
    let mut command = bat(&["/usr/bin/printenv", "BAT.NATIVE"]);
    command.env("BAT.NATIVE", "kept").env_remove("PATH");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"kept\n");

    let mut command = bat(&["/usr/bin/printenv", "PATH"]);
    command.env_remove("PATH");
    let output = run_piped(command, Vec::new());
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{}\n", dos.display()).as_bytes());
}

#[test]
fn direct_program_receives_the_startup_session_environment() {
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    let mut command = bat(&["/usr/bin/printenv", "PATH", "HOMEDRIVE", "HOMEPATH", "USERPROFILE"]);
    command.env_remove("PATH").env("HOME", "/tmp").env("USERPROFILE", "inherited");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        output.stdout,
        format!("{}\nA:\n\\tmp\n/tmp\n", dos.display()).as_bytes(),
        "{}",
        output.stderr
    );
}

#[test]
fn direct_program_preserves_native_path_bytes_after_startup_addition() {
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    let inherited = OsString::from_vec(b"/invalid-\xff:/usr/bin::/bin".to_vec());
    let mut command = bat(&["/usr/bin/printenv", "PATH"]);
    command.env("PATH", &inherited);
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(
        output.stdout,
        [dos.as_os_str().as_encoded_bytes(), b":/invalid-\xff:/usr/bin::/bin\n"].concat(),
        "{}",
        output.stderr
    );

    let inherited = format!("/usr/bin:{}", dos.display());
    let mut command = bat(&["/usr/bin/printenv", "PATH"]);
    command.env("PATH", &inherited);
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{inherited}\n").as_bytes());

    let mut command = bat(&["/usr/bin/printenv", "PATH"]);
    command.env("PATH", "");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, format!("{}:\n", dos.display()).as_bytes());
}

#[test]
fn ambiguous_session_home_prevents_child_start() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("direct-ambiguous-home");
    fs::create_dir_all(root.join("Sub")).unwrap();
    fs::create_dir_all(root.join("SUB")).unwrap();
    let mount = format!("w={}", root.display());
    let mut command = bat(&["-m", &mount, "/usr/bin/printf", "started"]);
    command.env("HOME", root.join("sUb")).env("PATH", "/usr/bin");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 127, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.contains("ambiguous"), "{}", output.stderr);
    assert!(!output.stderr.contains(root.to_str().unwrap()), "{}", output.stderr);

    for option in ["-c", "-k"] {
        let mut command = bat(&["-m", &mount, option, "/usr/bin/printf started"]);
        command.env("HOME", root.join("sUb")).env("PATH", "/usr/bin");
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 1, "{option}: {}", output.stderr);
        assert!(output.stdout.is_empty(), "{option}: {:?}", output.stdout);
        assert!(output.stderr.contains("ambiguous"), "{option}: {}", output.stderr);
        assert!(!output.stderr.contains(root.to_str().unwrap()), "{option}: {}", output.stderr);
    }
}

#[test]
fn direct_program_handles_executable_text_and_start_errors() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("direct-program");
    fs::create_dir_all(&directory).unwrap();
    let script = directory.join("script");
    fs::write(&script, b"printf '<%s>\\n' \"$1\"\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let output = run_piped(bat(&[script.to_str().unwrap(), "a b"]), Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"<a b>\n"[..]), "{}", output.stderr);

    let mut command = bat(&["script", "found"]);
    command.env("PATH", &directory);
    let output = run_piped(command, Vec::new());
    assert_eq!((output.status, output.stdout.as_slice()), (0, &b"<found>\n"[..]), "{}", output.stderr);

    fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).unwrap();
    let output = run_piped(bat(&[script.to_str().unwrap()]), Vec::new());
    assert_eq!(output.status, 126, "{}", output.stderr);
    assert!(!output.stderr.is_empty());

    let missing = directory.join("missing");
    let output = run_piped(bat(&[missing.to_str().unwrap()]), Vec::new());
    assert_eq!(output.status, 127, "{}", output.stderr);
    assert!(!output.stderr.is_empty());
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
        let output = run_piped(bat(&["-c", &format!("sh -c \"{script}\"")]), Vec::new());
        assert_eq!((output.status, output.stderr.as_str()), (expected, ""), "{script}");
    }
    let output = run_piped(bat(&["/bin/sh", "-c", "kill -TERM $$"]), Vec::new());
    assert_eq!((output.status, output.stderr.as_str()), (143, ""));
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
        let (mut process, command) = start_long_command("sh -c \"echo $$; exec sleep 30\"");
        process.signal(signal);
        assert_eq!(process.exit_code(), Some(expected));
        wait_for_process_end(command);
    }
}

#[test]
fn closed_output_pipe_ends_the_command() {
    let (mut process, command) = start_long_command("sh -c \"echo $$; exec yes\"");
    assert_eq!(process.exit_code(), Some(128 + libc::SIGPIPE));
    wait_for_process_end(command);
}

/// Runs `script` at the prompt in a scratch directory that holds `files`.
fn run_in_directory(name: &str, files: &[(&str, &str, u32)], script: &str) -> Printed {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    for (file, content, mode) in files {
        let path = directory.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(*mode)).unwrap();
    }
    let mut command = bat(&[]);
    command.current_dir(&directory);
    let output = run_piped(command, script.as_bytes().to_vec());
    Printed { stdout: String::from_utf8_lossy(&output.stdout).into_owned(), stderr: output.stderr }
}

struct Printed {
    stdout: String,
    stderr: String,
}

#[test]
fn batch_file_gets_its_parameters() {
    let files = [("p.bat", "@echo off\r\necho [%0] [%1] [%~2] [%*]\r\n", 0o644)];
    let output = run_in_directory("batch-parameters", &files, "p.bat a \"b c\" d\ncall p.bat x\n");
    assert_eq!(output.stdout, "[p.bat] [a] [b c] [a \"b c\" d]\n[p.bat] [x] [] [x]\n");
}

#[test]
fn exit_b_leaves_only_the_batch_file() {
    let files = [
        ("e.bat", "@echo off\r\nexit /b 4 & echo not reached\r\necho not reached\r\n", 0o644),
        ("k.bat", "@echo off\r\nexit /b\r\n", 0o644),
    ];
    let script = "e.bat\necho [%errorlevel%]\ncall k.bat\necho [%errorlevel%]\n";
    let output = run_in_directory("batch-exit-b", &files, script);
    assert_eq!(output.stdout, "[4]\n[4]\n");
}

#[test]
fn batch_file_without_exit_keeps_the_last_status_and_variables() {
    let files = [("s.bat", "@echo off\r\nset made=in batch\r\nexit /b 2\r\nset made=late\r\n", 0o644)];
    let output = run_in_directory("batch-variables", &files, "s.bat\necho [%made%] [%errorlevel%]\n");
    assert_eq!(output.stdout, "[in batch] [2]\n");
}

#[test]
fn echo_is_inherited_by_called_batch_files() {
    let files = [
        ("in.bat", "echo inner\r\n", 0o644),
        ("out.bat", "@echo off\r\ncall in.bat\r\n", 0o644),
    ];
    let output = run_in_directory("batch-echo", &files, "@echo off\nout.bat\n");
    assert_eq!(output.stdout, "inner\n");
}

#[test]
fn batch_nesting_is_limited() {
    let files = [("r.bat", "@echo off\r\ncall r.bat\r\n", 0o644)];
    let output = run_in_directory("batch-recursion", &files, "r.bat\necho back\n");
    assert!(output.stdout.ends_with("back\n"), "{}", output.stdout);
    assert!(output.stderr.contains("too deep"), "{}", output.stderr);
}

#[test]
fn executable_file_with_a_batch_name_is_still_a_batch_file() {
    let files = [("n.bat", "#!/usr/bin/env bat\n@echo [%1]\n", 0o755)];
    let output = run_in_directory("batch-native", &files, "n.bat x\n");
    assert!(output.stdout.contains("[x]"), "{}", output.stdout);
}

#[test]
fn unsupported_batch_features_are_reported() {
    let files = [("m.bat", "@echo off\r\necho %~dp0\r\necho after\r\n", 0o644)];
    let output = run_in_directory("batch-unsupported", &files, "m.bat\ncall :label\n");
    assert_eq!(output.stdout, "after\n");
    assert!(output.stderr.contains("modifiers"), "{}", output.stderr);
    assert!(output.stderr.contains("label"), "{}", output.stderr);
}

#[test]
fn setlocal_outside_a_batch_file_changes_nothing() {
    let output = run_in_directory("setlocal-prompt", &[], "set v=1\nsetlocal\nset v=2\nendlocal\necho [%v%]\n");
    assert_eq!(output.stdout, "[2]\n");
}

#[test]
fn setlocal_delayed_expansion_ends_with_the_batch_file() {
    let files = [("d.bat", "@echo off\r\nsetlocal enabledelayedexpansion\r\nset v=1\r\necho [!v!]\r\n", 0o644)];
    let output = run_in_directory("setlocal-delayed", &files, "d.bat\nset w=2\necho [!w!]\n");
    assert_eq!(output.stdout, "[1]\n[!w!]\n");
}

#[test]
fn setlocal_restores_the_current_directory() {
    let files = [("d.bat", "@echo off\r\nsetlocal\r\ncd sub\r\n", 0o644), ("sub/keep", "", 0o644)];
    let output = run_in_directory("setlocal-directory", &files, "d.bat\ncd sub\necho [%errorlevel%]\n");
    assert_eq!(output.stdout, "[0]\n", "{}", output.stderr);
}

#[test]
fn shift_reaches_parameters_beyond_the_ninth() {
    let files = [("s.bat", "@echo off\r\nshift\r\nshift\r\necho [%1] [%9]\r\n", 0o644)];
    let output = run_in_directory("shift-ninth", &files, "s.bat 1 2 3 4 5 6 7 8 9 10 11\n");
    assert_eq!(output.stdout, "[3] [11]\n");
}

#[test]
fn call_a_label_runs_a_subroutine() {
    let batch = "@echo off\r\ncall :sub a b & echo after\r\necho [%errorlevel%] [%v%]\r\n\
                 call :sub a b && echo not reached || echo failed\r\n\
                 call :nope\r\necho [%errorlevel%] continues\r\ngoto :eof\r\n:sub\r\n\
                 echo sub [%0] [%1] [%2]\r\nsetlocal\r\nset v=in\r\nexit /b 7\r\n";
    let output = run_in_directory("call-label", &[("c.bat", batch, 0o644)], "c.bat\n");
    assert_eq!(
        output.stdout,
        "sub [:sub] [a] [b]\nafter\n[7] []\nsub [:sub] [a] [b]\nfailed\n[1] continues\n",
        "{}",
        output.stderr
    );
    assert!(output.stderr.contains("cannot find the batch label specified - nope"), "{}", output.stderr);
}

#[test]
fn if_exist_checks_windows_paths() {
    let files = [
        ("Keep.txt", "present", 0o644),
        ("some folder/inside", "present", 0o644),
    ];
    let script = "if exist KEEP.TXT (echo file) else (echo no)\n\
                  if exist \"some folder\" (echo directory) else (echo no)\n\
                  if exist absent (echo no) else (echo missing)\n\
                  if not exist absent (echo not-missing) else (echo no)\n";
    let output = run_in_directory("if-exist", &files, script);
    assert_eq!(output.stdout, "file\ndirectory\nmissing\nnot-missing\n", "{}", output.stderr);
}

#[test]
fn for_d_expands_only_matching_directories() {
    let files = [
        ("d/Sub/inside", "present", 0o644),
        ("d/OTHER/inside", "present", 0o644),
        ("d/file.txt", "present", 0o644),
    ];
    let output = run_in_directory(
        "for-d",
        &files,
        "for /d %i in (d\\s*) do echo [%i]\nfor /d %i in (d\\?ther) do echo [%i]\n",
    );
    assert_eq!(output.stdout, "[d\\Sub]\n[d\\OTHER]\n", "{}", output.stderr);
}

#[test]
fn for_r_expands_matching_files_below_a_root() {
    let files = [
        ("d/root.txt", "present", 0o644),
        ("d/sub/Child.TXT", "present", 0o644),
        ("d/sub/deeper.txt", "present", 0o644),
        ("d/sub/nope.bin", "present", 0o644),
        ("d/sub/dir.txt/inside", "present", 0o644),
    ];
    let output = run_in_directory(
        "for-r",
        &files,
        "for /r d %i in (*.txt) do echo [%i]\n",
    );
    let lines: Vec<&str> = output.stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{}", output.stderr);
    for line in &lines {
        assert!(line.starts_with("[A:\\") && line.ends_with(']'), "{line}");
    }
    assert!(lines[0].ends_with("\\d\\root.txt]"), "{}", lines[0]);
    assert!(lines[1].ends_with("\\d\\sub\\Child.TXT]"), "{}", lines[1]);
    assert!(lines[2].ends_with("\\d\\sub\\deeper.txt]"), "{}", lines[2]);
}

#[test]
fn for_f_tokenizes_file_lines() {
    let files = [(
        "lines.txt",
        "; comment\r\none two three\r\n\r\n   alpha beta\r\nfirst,second,third\r\n",
        0o644,
    )];
    let output = run_in_directory(
        "for-f",
        &files,
        "for /f \"tokens=1,2\" %i in (lines.txt) do echo [%i][%j]\n\
         for /f \"tokens=1,2 delims=,\" %i in (lines.txt) do echo [%i][%j]\n\
         for /f \"tokens=*\" %i in (lines.txt) do echo [%i]\n",
    );
    assert_eq!(
        output.stdout,
        "[one][two]\n[alpha][beta]\n[first,second,third][]\n\
         [one two three][]\n[   alpha beta][]\n[first][second]\n\
         [one two three]\n[alpha beta]\n[first,second,third]\n",
        "{}",
        output.stderr
    );
}

#[test]
fn for_f_skip_counts_physical_lines() {
    let files = [("lines.txt", "first\r\n; comment\r\n\r\nfourth\r\n", 0o644)];
    let output = run_in_directory(
        "for-f-skip",
        &files,
        "for /f \"skip=2 tokens=1\" %i in (lines.txt) do echo [%i]\n",
    );
    assert_eq!(output.stdout, "[fourth]\n", "{}", output.stderr);
}

#[test]
fn for_f_uses_the_configured_eol_character() {
    let files = [("lines.txt", "; ordinary\r\nb comment\r\nvalue\r\n", 0o644)];
    let output = run_in_directory(
        "for-f-eol",
        &files,
        "for /f \"eol=b tokens=*\" %i in (lines.txt) do echo [%i]\n",
    );
    assert_eq!(output.stdout, "[; ordinary]\n[value]\n", "{}", output.stderr);
}

#[test]
fn for_f_expands_token_ranges() {
    let files = [("lines.txt", "a b c d e f\n", 0o644)];
    let output = run_in_directory(
        "for-f-ranges",
        &files,
        "for /f \"tokens=1-3,5\" %i in (lines.txt) do echo [%i][%j][%k][%l]\n",
    );
    assert_eq!(output.stdout, "[a][b][c][e]\n", "{}", output.stderr);
}

#[test]
fn goto_a_missing_label_ends_the_batch_file() {
    let files = [("m.bat", "@echo off\r\ngoto nowhere\r\necho not reached\r\n", 0o644)];
    let output = run_in_directory("goto-missing", &files, "m.bat\necho [%errorlevel%]\n");
    assert_eq!(output.stdout, "[1]\n");
    assert!(output.stderr.contains("cannot find the batch label specified - nowhere"), "{}", output.stderr);
}
