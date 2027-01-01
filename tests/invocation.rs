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
    BufReader::new(process.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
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
    assert_eq!(
        (output.stdout.as_slice(), output.stderr.as_str()),
        (&b"out\n"[..], "err\n")
    );

    // Without a command the interpreter reads its commands from standard input.
    let output = run_piped(bat(&[]), b"echo from-stdin\nexit 3\n".to_vec());
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (3, &b"from-stdin\n"[..])
    );
}

#[test]
fn child_file_redirections_preserve_binary_bytes() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("child-file-redirections");
    fs::create_dir_all(&directory).unwrap();
    let binary: Vec<u8> = (0..=255u8).cycle().take(64 * 1024).collect();
    fs::write(directory.join("input.bin"), &binary).unwrap();

    let mut command = bat(&["-c", "cat < input.bin > output.bin"]);
    command.current_dir(&directory);
    let output = run_piped(command, Vec::new());

    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read(directory.join("output.bin")).unwrap(), binary);
}

#[test]
fn command_forms_run_the_command_and_exit_or_stay() {
    let output = run_piped(
        bat(&["-k", "cd /tmp\nset X=kept"]),
        b"echo %X% %CD%\nexit 4\n".to_vec(),
    );
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (4, &b"kept A:\\tmp\n"[..])
    );

    // `bat` has Unix-style options only: these are paths, not options.
    for word in ["/c", "/k", "/?", "-C"] {
        let output = run_piped(bat(&[word, "echo ran"]), Vec::new());
        assert_eq!(
            (output.status, output.stdout.as_slice()),
            (127, &b""[..]),
            "{word}"
        );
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
    assert_eq!(
        output.stdout,
        b"[from-bat]\nrecovered\n<two words><><x&y><x|y>"
    );
}

#[test]
fn exit_b_outside_batch_ends_the_interpreter_route() {
    let output = run_piped(bat(&["-c", "exit /b 7 & echo unreachable"]), Vec::new());
    assert_eq!(output.status, 7);
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, "");
}

#[test]
fn keep_command_retains_interpreter_state_and_exit_ends_it() {
    let output = run_piped(
        bat(&["-k", "cd /tmp\nset Greeting=kept"]),
        b"echo %Greeting% %CD%\nexit 4\necho skipped\n".to_vec(),
    );
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (4, &b"kept A:\\tmp\n"[..])
    );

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
        (
            &["-q", "-k", "echo"],
            b"echo\n",
            b"ECHO is off.\nECHO is off.\n",
        ),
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
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (127, &b""[..]),
        "{}",
        output.stderr
    );
    assert!(output.stderr.contains("-q"), "{}", output.stderr);
}

#[test]
fn delayed_expansion_is_off_until_asked_for() {
    let text = "set v=old\nset v=new& echo [%v%] [!v!]";
    let output = run_piped(bat(&["-c", text]), Vec::new());
    assert_eq!(output.stdout, b"[old] [!v!]\n", "{}", output.stderr);

    for option in ["--delayed-expansion", "--delayed-expansion=on"] {
        let output = run_piped(bat(&[option, "-c", text]), Vec::new());
        assert_eq!(
            output.stdout, b"[old] [new]\n",
            "{option}: {}",
            output.stderr
        );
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
        bat(&[
            "-c",
            "set v=1\nsetlocal\nset v=2\nendlocal\nset v\necho %errorlevel%",
        ]),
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
        assert_eq!(
            (output.status, output.stdout.as_slice()),
            (127, &b""[..]),
            "{arguments:?}"
        );
        assert!(
            output.stderr.contains("--delayed-expansion"),
            "{}",
            output.stderr
        );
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
    let output = run_piped(
        bat(&["-c", "/usr/bin/printf '<%s>'", "two words", "bad\"arg"]),
        Vec::new(),
    );
    assert_ne!(output.status, 0);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(
        output.stderr.to_lowercase().contains("quote"),
        "{}",
        output.stderr
    );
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
    let native_path = [
        dos.as_os_str().as_encoded_bytes(),
        b":/invalid-\xff:/usr/bin::/bin\n",
    ]
    .concat();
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
        assert_eq!(
            output.stdout,
            native_path.repeat(*repetitions),
            "{arguments:?}: {}",
            output.stderr
        );
    }

    let inherited = format!("/usr/bin:{}", dos.display());
    for option in ["-c", "-k"] {
        let mut command = bat(&[option, "/usr/bin/printenv PATH"]);
        command.env("PATH", &inherited);
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(
            output.stdout,
            format!("{inherited}\n").as_bytes(),
            "{option}"
        );

        let mut command = bat(&[option, "/usr/bin/printenv PATH"]);
        command.env("PATH", "");
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 0, "{option}: {}", output.stderr);
        assert_eq!(
            output.stdout,
            format!("{}:\n", dos.display()).as_bytes(),
            "{option}"
        );
    }
}

#[test]
fn command_run_receives_session_path_and_home() {
    let dos = std::path::Path::new(env!("CARGO_BIN_EXE_bat")).with_file_name("dos");
    let mut command = bat(&[
        "-c",
        "/usr/bin/printenv PATH HOMEDRIVE HOMEPATH USERPROFILE",
    ]);
    command
        .env_remove("PATH")
        .env("HOME", "/tmp")
        .env("USERPROFILE", "inherited");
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
        (
            "set PATH=A:\\usr\\bin",
            "/usr/bin/printenv PATH",
            "/usr/bin\n",
        ),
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
    let mut command = bat(&[
        "/usr/bin/printenv",
        "PATH",
        "HOMEDRIVE",
        "HOMEPATH",
        "USERPROFILE",
    ]);
    command
        .env_remove("PATH")
        .env("HOME", "/tmp")
        .env("USERPROFILE", "inherited");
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
        [
            dos.as_os_str().as_encoded_bytes(),
            b":/invalid-\xff:/usr/bin::/bin\n"
        ]
        .concat(),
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
    command
        .env("HOME", root.join("sUb"))
        .env("PATH", "/usr/bin");
    let output = run_piped(command, Vec::new());
    assert_eq!(output.status, 127, "{}", output.stderr);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.contains("ambiguous"), "{}", output.stderr);
    assert!(
        !output.stderr.contains(root.to_str().unwrap()),
        "{}",
        output.stderr
    );

    for option in ["-c", "-k"] {
        let mut command = bat(&["-m", &mount, option, "/usr/bin/printf started"]);
        command
            .env("HOME", root.join("sUb"))
            .env("PATH", "/usr/bin");
        let output = run_piped(command, b"exit\n".to_vec());
        assert_eq!(output.status, 1, "{option}: {}", output.stderr);
        assert!(output.stdout.is_empty(), "{option}: {:?}", output.stdout);
        assert!(
            output.stderr.contains("ambiguous"),
            "{option}: {}",
            output.stderr
        );
        assert!(
            !output.stderr.contains(root.to_str().unwrap()),
            "{option}: {}",
            output.stderr
        );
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
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (0, &b"<a b>\n"[..]),
        "{}",
        output.stderr
    );

    let mut command = bat(&["script", "found"]);
    command.env("PATH", &directory);
    let output = run_piped(command, Vec::new());
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (0, &b"<found>\n"[..]),
        "{}",
        output.stderr
    );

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
    let output = run_piped(
        bat(&["-m", "c=/tmp", "-m", "d=/", "-c", "echo ran"]),
        Vec::new(),
    );
    assert_eq!(
        (output.status, output.stdout.as_slice()),
        (0, &b"ran\n"[..]),
        "{}",
        output.stderr
    );

    for arguments in [&["-m", "c=relative", "-c", "echo ran"][..], &["-m"]] {
        let output = run_piped(bat(arguments), Vec::new());
        assert_eq!(
            (output.status, output.stdout.as_slice()),
            (127, &b""[..]),
            "{arguments:?}"
        );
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
            assert!(
                text.contains(form),
                "{option} does not explain {form:?}: {text}"
            );
        }
        assert!(!text.to_lowercase().contains("daemon"), "{text}");
    }
    let output = run_piped(bat(&["--version"]), Vec::new());
    let version = std::str::from_utf8(&output.stdout).unwrap().trim();
    let parts: Vec<_> = version.strip_prefix("bat ").unwrap().split('.').collect();
    assert_eq!(parts.len(), 4, "{version}");
    assert!(
        parts.iter().all(|part| part.parse::<u64>().is_ok()),
        "{version}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn help_and_version_report_output_errors() {
    use std::io::Read;

    for option in ["--help", "--version"] {
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let mut command = bat(&[option]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::from(full))
            .stderr(Stdio::piped());
        let mut process = Running(command.spawn().expect("start bat"));
        assert_ne!(process.exit_code(), Some(0), "{option}");
        let mut error = String::new();
        process
            .0
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut error)
            .unwrap();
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
        command
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)));
        let mut process = Running(command.spawn().expect("start bat"));
        assert_eq!(process.exit_code(), Some(0), "{option}");
    }
}

#[test]
fn command_ended_by_a_signal_gives_128_plus_its_number() {
    for (script, expected) in [("kill -TERM $$", 143), ("kill -KILL $$", 137)] {
        let output = run_piped(bat(&["-c", &format!("sh -c \"{script}\"")]), Vec::new());
        assert_eq!(
            (output.status, output.stderr.as_str()),
            (expected, ""),
            "{script}"
        );
    }
    let output = run_piped(bat(&["/bin/sh", "-c", "kill -TERM $$"]), Vec::new());
    assert_eq!((output.status, output.stderr.as_str()), (143, ""));
}

/// Starts a command that reports its PID and then runs for a long time.
fn start_long_command(script: &str) -> (Running, i32) {
    let mut command = bat(&["-c", script]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut line = String::new();
    // Dropping the reader afterwards closes the output pipe.
    BufReader::new(process.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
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
    Printed {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: output.stderr,
    }
}

#[test]
fn type_copies_one_file_byte_for_byte() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("type-file");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let bytes = b"first\0\xfflast";
    fs::write(directory.join("with space.bin"), bytes).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"type \"with space.bin\"\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, [bytes.as_slice(), b"[0]\n"].concat());
    assert_eq!(output.stderr, "");
}

#[test]
fn type_reports_missing_operand_and_file() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("type-errors");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"type\n type missing.txt\n".to_vec());
    assert_eq!(output.stdout, b"");
    assert_eq!(output.status, 1);
    assert!(output
        .stderr
        .contains("The syntax of the command is incorrect."));
    assert!(
        output
            .stderr
            .contains("The system cannot find the path specified."),
        "{}",
        output.stderr
    );
}

#[test]
fn type_concatenates_multiple_files_without_separators() {
    let output = run_in_directory(
        "type-multiple",
        &[("one", "one", 0o644), ("two", "two", 0o644)],
        "type one two\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "onetwo[0]\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn type_stops_after_a_later_missing_operand() {
    let output = run_in_directory(
        "type-partial-failure",
        &[("first", "FIRST", 0o644), ("last", "LAST", 0o644)],
        "type first missing last\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "FIRST[1]\n");
    assert!(output
        .stderr
        .contains("system cannot find the path specified"));
}

#[test]
fn type_expands_filename_patterns_in_order() {
    let output = run_in_directory(
        "type-wildcard",
        &[
            ("b.txt", "b", 0o644),
            ("a.txt", "a", 0o644),
            ("keep.bin", "x", 0o644),
        ],
        "type *.txt\n",
    );
    assert_eq!(output.stdout, "ab");
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_b_lists_sorted_non_hidden_names_and_a_pattern() {
    let files = [
        ("Z.txt", "z", 0o644),
        ("alpha.txt", "a", 0o644),
        ("middle.bin", "m", 0o644),
        (".hidden.txt", "h", 0o644),
        ("sub/inside.txt", "i", 0o644),
    ];
    let output = run_in_directory("dir-bare", &files, "dir /b\ndir \"sub\" /b\ndir *.txt /b\n");
    assert_eq!(
        output.stdout,
        "alpha.txt\nmiddle.bin\nsub\nZ.txt\ninside.txt\nalpha.txt\nZ.txt\n"
    );
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_b_reports_a_missing_path() {
    let output = run_in_directory("dir-missing", &[], "dir missing /b\necho [%errorlevel%]\n");
    assert_eq!(output.stdout, "[1]\n");
    assert_eq!(
        output.stderr,
        "The system cannot find the path specified.\n"
    );
}

#[test]
fn dir_reports_unsupported_options_before_path_lookup() {
    let output = run_in_directory("dir-option", &[], "dir /b /z\necho [%errorlevel%]\n");
    assert_eq!(output.stdout, "[1]\n");
    assert_eq!(output.stderr, "DIR option is not supported: /z\n");
}

#[test]
fn dir_q_and_x_select_detailed_output() {
    let output = run_in_directory("dir-detailed", &[], "dir /q /x\necho [%errorlevel%]\n");
    assert!(output.stdout.starts_with(" Directory of "));
    assert!(output.stdout.ends_with("[0]\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_b_lowercases_display_in_either_option_order() {
    let files = [("zulu.TXT", "m", 0o644), ("Alpha.BIN", "a", 0o644)];
    let first = run_in_directory("dir-lowercase-one", &files, "dir /b /l\n");
    let second = run_in_directory("dir-lowercase-two", &files, "dir /l /b\n");
    assert!(first.stdout.contains("zulu.txt\n"));
    assert!(first.stdout.contains("alpha.bin\n"));
    assert_eq!(second.stdout, first.stdout);
    assert_eq!(first.stderr, "");
    assert_eq!(second.stderr, "");
}

#[test]
fn dir_d_renders_wide_bracketed_rows() {
    let files = [
        ("alpha", "a", 0o644),
        ("bravo", "b", 0o644),
        ("charlie", "c", 0o644),
        ("Folder/item", "x", 0o644),
    ];
    let output = run_in_directory("dir-wide", &files, "dir /d\n");
    assert_eq!(output.stdout, "alpha     bravo     charlie   [Folder]  \n");
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_b_s_lists_full_paths_recursively() {
    let files = [
        ("root/z.txt", "z", 0o644),
        ("root/sub/a.txt", "a", 0o644),
        ("root/sub/keep.bin", "k", 0o644),
    ];
    let output = run_in_directory("dir-recursive", &files, "dir /b /s root\\*.txt\n");
    assert!(
        output.stdout.contains("\\root\\sub\\a.txt\n"),
        "{}",
        output.stdout
    );
    assert!(
        output.stdout.contains("\\root\\z.txt\n"),
        "{}",
        output.stdout
    );
    assert!(!output.stdout.contains("keep.bin"));
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_s_renders_detailed_sections_for_each_directory() {
    let files = [
        ("root/one.txt", "one", 0o644),
        ("root/sub/two.txt", "two", 0o644),
    ];
    let output = run_in_directory("dir-detailed-recursive", &files, "dir root /s\n");
    let root = " Directory of A:\\home\\bart\\RustroverProjects\\cmd\\target\\tmp\\dir-detailed-recursive\\root";
    let sub = format!("{root}\\sub");
    assert!(output.stdout.contains(root));
    assert!(output.stdout.contains(&sub));
    assert!(output.stdout.contains("one.txt"));
    assert!(output.stdout.contains("two.txt"));
    assert!(output.stdout.find(root).unwrap() < output.stdout.find(&sub).unwrap());
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_a_filters_hidden_and_directory_attributes() {
    let files = [
        (".hidden.txt", "h", 0o644),
        ("visible.txt", "v", 0o644),
        ("folder/item", "i", 0o644),
    ];
    let all = run_in_directory("dir-attrs-all", &files, "dir /b /a\n");
    assert!(all.stdout.contains(".hidden.txt\n"));
    assert!(all.stdout.contains("folder\n"));
    let hidden = run_in_directory("dir-attrs-hidden", &files, "dir /b /a:h\n");
    assert_eq!(hidden.stdout, ".hidden.txt\n");
    let files_only = run_in_directory("dir-attrs-files", &files, "dir /b /a:-d\n");
    assert!(files_only.stdout.contains("visible.txt\n"));
    assert!(!files_only.stdout.contains("folder\n"));
}

#[test]
fn dir_a_l_filters_symbolic_links() {
    use std::os::unix::fs::symlink;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("dir-reparse");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("real-dir")).unwrap();
    fs::write(directory.join("real.txt"), b"x").unwrap();
    symlink("real.txt", directory.join("link.txt")).unwrap();
    symlink("real-dir", directory.join("link-dir")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"dir /a:l /b\ndir /a:-l /b\n".to_vec());
    assert_eq!(output.stdout, b"link-dir\nlink.txt\nreal-dir\nreal.txt\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn dir_o_sorts_by_multiple_keys_and_reverse() {
    let files = [
        ("a.txt", "12345", 0o644),
        ("b.txt", "1", 0o644),
        ("folder/item", "x", 0o644),
    ];
    let by_size = run_in_directory("dir-sort-size", &files, "dir /b /a:-d /o:s\n");
    assert_eq!(by_size.stdout, "b.txt\na.txt\n");
    let reverse_name = run_in_directory("dir-sort-name", &files, "dir /b /o:-n\n");
    assert_eq!(reverse_name.stdout, "folder\nb.txt\na.txt\n");
}

#[test]
fn dir_t_accepts_write_creation_and_access_time_fields() {
    for field in ["w", "c", "a"] {
        let output = run_in_directory(
            &format!("dir-time-{field}"),
            &[("file.txt", "x", 0o644)],
            &format!("dir /n /t:{field}\n"),
        );
        assert!(
            output.stdout.starts_with(" Directory of "),
            "{field}: {}",
            output.stderr
        );
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn dir_w_matches_current_wide_rendering() {
    let files = [("alpha", "a", 0o644), ("Folder/item", "x", 0o644)];
    let wide = run_in_directory("dir-wide-w", &files, "dir /w\n");
    let columns = run_in_directory("dir-wide-d", &files, "dir /d\n");
    assert_eq!(wide.stdout, columns.stdout);
    assert_eq!(wide.stderr, "");
    assert_eq!(columns.stderr, "");
}

#[test]
fn dir_four_year_option_does_not_change_bare_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-four-plain", &files, "dir /b\n");
    let four = run_in_directory("dir-four-active", &files, "dir /b /4\n");
    assert_eq!(four.stdout, plain.stdout);
    assert_eq!(four.stderr, "");
}

#[test]
fn dir_thousand_separator_options_do_not_change_bare_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    for option in ["/c", "/-c", "/c /-c", "/-c /c"] {
        let output = run_in_directory(
            &format!("dir-thousand-{}", option.replace(['/', '-'], "")),
            &files,
            &format!("dir /b {option}\n"),
        );
        assert_eq!(output.stdout, "Mixed.TXT\n", "{option}");
        assert_eq!(output.stderr, "", "{option}");
    }
}

#[test]
fn dir_long_format_option_does_not_change_bare_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-long-plain", &files, "dir /b\n");
    let long = run_in_directory("dir-long-active", &files, "dir /b /n\n");
    assert_eq!(long.stdout, plain.stdout);
    assert_eq!(long.stderr, "");
}

#[test]
fn dir_long_format_uses_central_entry_metadata() {
    let output = run_in_directory(
        "dir-long-metadata",
        &[("file.txt", "12345", 0o644), ("folder/item", "x", 0o644)],
        "dir /n /4\n",
    );
    let lines: Vec<_> = output.stdout.lines().collect();
    assert_eq!(lines.len(), 6);
    assert!(lines[0].starts_with(" Directory of "));
    assert_eq!(lines[1], "");
    assert!(
        lines[2..4].iter().any(|line| line.ends_with("5 file.txt")),
        "{}",
        output.stdout
    );
    assert!(lines
        .iter()
        .skip(2)
        .take(2)
        .any(|line| line.contains("<DIR>") && line.ends_with("folder")));
    assert!(lines
        .iter()
        .skip(2)
        .take(2)
        .any(|line| line[0..4].chars().all(|c| c.is_ascii_digit())));
    assert!(
        output
            .stdout
            .lines()
            .last()
            .unwrap()
            .starts_with("               1 Dir(s)  "),
        "{}",
        output.stdout
    );
    assert!(output.stdout.contains(" bytes free\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn plain_dir_uses_the_detailed_renderer() {
    let plain = run_in_directory("dir-default-detailed", &[("file.txt", "x", 0o644)], "dir\n");
    let explicit = run_in_directory(
        "dir-explicit-detailed",
        &[("file.txt", "x", 0o644)],
        "dir /n\n",
    );
    let plain_body = plain.stdout.split_once("\n\n").unwrap().1;
    let explicit_body = explicit.stdout.split_once("\n\n").unwrap().1;
    assert_eq!(
        plain_body.lines().take(2).collect::<Vec<_>>(),
        explicit_body.lines().take(2).collect::<Vec<_>>()
    );
    assert_eq!(plain.stderr, "");
}

#[test]
fn dir_pause_option_does_not_page_redirected_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-pause-plain", &files, "dir /b\n");
    let paused = run_in_directory("dir-pause-active", &files, "dir /b /p\n");
    assert_eq!(paused.stdout, plain.stdout);
    assert_eq!(paused.stderr, "");
}

#[test]
fn dir_owner_option_does_not_change_bare_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-owner-plain", &files, "dir /b\n");
    let owner = run_in_directory("dir-owner-active", &files, "dir /b /q\n");
    assert_eq!(owner.stdout, plain.stdout);
    assert_eq!(owner.stderr, "");
}

#[test]
fn dir_stream_option_does_not_change_bare_output() {
    let files = [("Mixed.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-stream-plain", &files, "dir /b\n");
    let streams = run_in_directory("dir-stream-active", &files, "dir /b /r\n");
    assert_eq!(streams.stdout, plain.stdout);
    assert_eq!(streams.stderr, "");
}

#[test]
fn dir_short_name_option_does_not_change_bare_output() {
    let files = [("Long File Name.TXT", "m", 0o644)];
    let plain = run_in_directory("dir-short-plain", &files, "dir /b\n");
    let short = run_in_directory("dir-short-active", &files, "dir /b /x\n");
    assert_eq!(short.stdout, plain.stdout);
    assert_eq!(short.stderr, "");
}

#[test]
fn dir_b_omits_entries_hidden_by_deeper_mounts() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("dir-hidden-mount");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("home/user")).unwrap();
    fs::write(directory.join("visible.txt"), b"visible").unwrap();
    let mut command = bat(&[]);
    command
        .args([
            "-m",
            &format!("c={}", directory.display()),
            "-m",
            "c:\\home=",
            "-m",
            &format!("c:\\users={}", directory.join("home").display()),
            "-q",
            "-c",
            "dir /b c:\\",
        ])
        .env_remove("PROMPT")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = run_piped(command, Vec::new());
    assert!(output
        .stdout
        .split(|&byte| byte == b'\n')
        .any(|line| line.eq_ignore_ascii_case(b"Users")));
    assert!(!output.stdout.eq_ignore_ascii_case(b"home\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn attrib_hidden_override_is_shared_and_visible_to_dir() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-hidden");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-hidden-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("normal"), b"x").unwrap();
    fs::write(directory.join(".dot"), b"d").unwrap();

    let mut set = bat(&[]);
    set.current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(set, b"attrib +h normal\nattrib -h .dot\n".to_vec());
    assert_eq!(output.status, 0);
    assert_eq!(output.stderr, "");

    let mut list = bat(&[]);
    list.current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(list, b"dir /b\n".to_vec());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.lines().any(|line| line == ".dot"));
    assert!(!stdout.lines().any(|line| line == "normal"));
}

#[test]
fn attrib_hidden_wildcard_updates_all_matches() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-hidden-wildcard");
    let home =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-hidden-wildcard-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("one.txt"), b"1").unwrap();
    fs::write(directory.join("two.txt"), b"2").unwrap();
    fs::write(directory.join("keep.bin"), b"k").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(command, b"attrib +h *.txt\ndir /b\n".to_vec());
    assert_eq!(output.stdout, b"keep.bin\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn wildcard_file_commands_skip_effective_hidden_entries() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wildcard-hidden-state");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wildcard-hidden-state-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("copy-target")).unwrap();
    fs::create_dir_all(directory.join("move-target")).unwrap();
    fs::create_dir_all(&home).unwrap();
    for name in [
        "hidden.cpy",
        "hidden.mov",
        "hidden.ren",
        "hidden.typ",
        "hidden.for",
    ] {
        fs::write(directory.join(name), b"hidden").unwrap();
    }
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"attrib +h hidden.*\n\
copy *.cpy copy-target\n\
move *.mov move-target\n\
ren *.ren *.new\n\
type *.typ\n\
for %i in (*.for) do echo %i\n\
type hidden.typ\n"
            .to_vec(),
    );
    assert!(output.stdout.ends_with(b"hidden"));
    assert!(!directory.join("copy-target/hidden.cpy").exists());
    assert!(directory.join("hidden.mov").exists());
    assert!(directory.join("hidden.ren").exists());
    assert!(!directory.join("hidden.new").exists());
    assert_eq!(output.stderr.matches("system cannot find").count(), 4);
}

#[test]
fn attrib_displays_effective_hidden_state() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-display");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-display-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join(".dot"), b"d").unwrap();
    fs::write(directory.join("normal"), b"n").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(command, b"attrib +h normal\nattrib *\n".to_vec());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout
        .lines()
        .any(|line| line.starts_with("H  ") && line.ends_with("\\.dot")));
    assert!(stdout
        .lines()
        .any(|line| line.starts_with("H  ") && line.ends_with("\\normal")));
    assert_eq!(output.stderr, "");
}

#[test]
fn bare_attrib_displays_current_directory() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare-attrib");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare-attrib-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join(".hidden"), b"h").unwrap();
    fs::write(directory.join("visible"), b"v").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(command, b"attrib\n".to_vec());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout
        .lines()
        .any(|line| line.starts_with("H  ") && line.ends_with("\\.hidden")));
    assert!(stdout
        .lines()
        .any(|line| line.starts_with("   ") && line.ends_with("\\visible")));
    assert_eq!(output.stderr, "");
}

#[test]
fn attrib_hidden_override_survives_product_rename_and_move() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-ren-move");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("attrib-ren-move-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("destination")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("old"), b"x").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"attrib +h old\nren old renamed\nmove renamed destination\n".to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(command, b"dir destination /b\n".to_vec());
    assert_eq!(output.stdout, b"");
}

#[test]
fn del_and_erase_delete_one_regular_file() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("delete-file");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("First File.txt"), b"first").unwrap();
    fs::write(directory.join("Second.txt"), b"second").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"del \"first file.txt\"\nerase SECOND.TXT\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.stdout, b"[0]\n");
    assert_eq!(output.stderr, "");
    assert!(!directory.join("First File.txt").exists());
    assert!(!directory.join("Second.txt").exists());
}

#[test]
fn del_refuses_invalid_single_file_requests() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("delete-errors");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("keep")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"del\ndel missing.txt\ndel /q keep\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.stdout, b"[0]\n");
    assert!(output
        .stderr
        .contains("The syntax of the command is incorrect."));
    assert!(output
        .stderr
        .contains("The system cannot find the path specified."));
    assert!(directory.join("keep").is_dir());
}

#[test]
fn del_accepts_force_and_quiet_policy_switches() {
    let output = run_in_directory(
        "del-switches",
        &[("source.txt", "x", 0o644)],
        "del /f /q source.txt\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
}

#[test]
fn del_s_applies_pattern_recursively_without_following_symlinks() {
    let files = [
        ("tree/a.txt", "a", 0o644),
        ("tree/sub/b.txt", "b", 0o644),
        ("tree/sub/keep.bin", "k", 0o644),
    ];
    let output = run_in_directory("del-recursive", &files, "del /s /q tree\\*.txt\n");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-recursive");
    assert!(!root.join("tree/a.txt").exists());
    assert!(!root.join("tree/sub/b.txt").exists());
    assert!(root.join("tree/sub/keep.bin").exists());
}

#[test]
fn del_wildcard_deletes_matching_files_and_symlink_entries() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("delete-wildcard");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("kept.txt")).unwrap();
    fs::write(directory.join("A.txt"), b"a").unwrap();
    fs::write(directory.join("z.txt"), b"z").unwrap();
    fs::write(directory.join("keep.bin"), b"k").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("A.txt", directory.join("link.txt")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"erase *.TXT\necho [%errorlevel%]\n".to_vec());
    assert_eq!(output.stdout, b"[0]\n");
    assert_eq!(output.stderr, "");
    assert!(!directory.join("A.txt").exists());
    assert!(!directory.join("z.txt").exists());
    assert!(directory.join("kept.txt").is_dir());
    assert!(directory.join("keep.bin").is_file());
    #[cfg(unix)]
    assert!(directory.join("link.txt").symlink_metadata().is_err());
}

#[test]
fn del_directory_confirms_and_deletes_direct_regular_files() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-directory-operand");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("folder/sub")).unwrap();
    fs::write(directory.join("folder/one.txt"), b"one").unwrap();
    fs::write(directory.join("folder/two.txt"), b"two").unwrap();
    fs::write(directory.join("folder/sub/kept.txt"), b"kept").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"del folder\nN\n".to_vec());
    assert!(output.stdout.ends_with(b"folder\\*, Are you sure (Y/N)? "));
    assert!(directory.join("folder/one.txt").is_file());

    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"del folder\nY\n".to_vec());
    assert!(output.stdout.ends_with(b"folder\\*, Are you sure (Y/N)? "));
    assert!(!directory.join("folder/one.txt").exists());
    assert!(!directory.join("folder/two.txt").exists());
    assert!(directory.join("folder/sub/kept.txt").is_file());

    fs::write(directory.join("folder/quiet.txt"), b"q").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"del /q folder\n".to_vec());
    assert_eq!(output.stdout, b"");
    assert!(!directory.join("folder/quiet.txt").exists());
}

#[test]
fn del_removes_symlink_entries_without_deleting_targets() {
    use std::os::unix::fs::symlink;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-link-targets");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("target-dir")).unwrap();
    fs::write(directory.join("target.txt"), b"target").unwrap();
    fs::write(directory.join("target-dir/inside"), b"inside").unwrap();
    symlink("target.txt", directory.join("file-link")).unwrap();
    symlink("target-dir", directory.join("dir-link")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"del file-link dir-link\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(!directory.join("file-link").exists());
    assert!(!directory.join("dir-link").exists());
    assert_eq!(fs::read(directory.join("target.txt")).unwrap(), b"target");
    assert_eq!(
        fs::read(directory.join("target-dir/inside")).unwrap(),
        b"inside"
    );
}

#[test]
fn del_accepts_multiple_names_and_patterns() {
    let output = run_in_directory(
        "del-multiple",
        &[
            ("one.txt", "1", 0o644),
            ("two space.txt", "2", 0o644),
            ("a.log", "a", 0o644),
            ("b.log", "b", 0o644),
            ("keep.bin", "k", 0o644),
        ],
        "erase one.txt \"two space.txt\" *.log\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-multiple");
    assert!(!root.join("one.txt").exists());
    assert!(!root.join("two space.txt").exists());
    assert!(!root.join("a.log").exists());
    assert!(!root.join("b.log").exists());
    assert!(root.join("keep.bin").exists());
}

#[test]
fn del_attribute_selection_uses_effective_hidden_state() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-hidden-attributes");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-hidden-attributes-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("visible.txt"), b"v").unwrap();
    fs::write(directory.join(".dot.txt"), b"d").unwrap();
    fs::write(directory.join("product.txt"), b"p").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"attrib +h product.txt\n\
del /a:h *.txt /q\n"
            .to_vec(),
    );
    assert_eq!(output.stderr, "");
    assert!(directory.join("visible.txt").is_file());
    assert!(!directory.join(".dot.txt").exists());
    assert!(!directory.join("product.txt").exists());
}

#[test]
fn del_p_confirms_each_file_through_standard_input() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-confirmation");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("one.txt"), b"one").unwrap();
    fs::write(directory.join("two.txt"), b"two").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"del /p *.txt\nY\nN\n".to_vec());
    assert!(output.stdout.starts_with(b"Delete one.txt (Y/N)? "));
    assert!(output.stdout.ends_with(b"Delete two.txt (Y/N)? "));
    assert!(!directory.join("one.txt").exists());
    assert!(directory.join("two.txt").exists());
    assert_eq!(output.stderr, "");
}

#[test]
fn del_q_suppresses_confirmation() {
    let output = run_in_directory(
        "del-quiet-confirmation",
        &[("file.txt", "file", 0o644)],
        "del /p /q file.txt\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("del-quiet-confirmation");
    assert!(!root.join("file.txt").exists());
}

#[test]
fn move_renames_and_moves_one_regular_file() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-file");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("destination")).unwrap();
    fs::write(directory.join("First File.txt"), b"moved").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"move \"first file.txt\" renamed.txt\nmove renamed.txt destination\\\necho [%errorlevel%]\n"
            .to_vec(),
    );
    assert_eq!(
        output.stdout,
        b"        1 file(s) moved.\n        1 file(s) moved.\n[0]\n"
    );
    assert_eq!(output.stderr, "");
    assert_eq!(
        fs::read(directory.join("destination/renamed.txt")).unwrap(),
        b"moved"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn move_copies_and_removes_a_file_across_filesystems() {
    use std::os::unix::fs::MetadataExt;

    let source_root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-cross-device");
    let target_root = std::path::Path::new("/dev/shm").join("bat-move-cross-device");
    let _ = fs::remove_dir_all(&source_root);
    let _ = fs::remove_dir_all(&target_root);
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(&target_root).unwrap();
    fs::write(source_root.join("source.bin"), b"\0cross-device\xff").unwrap();
    assert_ne!(
        fs::metadata(&source_root).unwrap().dev(),
        fs::metadata(&target_root).unwrap().dev()
    );

    let mount = format!("w={}", target_root.display());
    let mut command = bat(&["-m", &mount]);
    command.current_dir(&source_root).env_remove("PROMPT");
    let output = run_piped(command, b"move source.bin w:\\target.bin\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"        1 file(s) moved.\n");
    assert_eq!(output.stderr, "");
    assert!(!source_root.join("source.bin").exists());
    assert_eq!(
        fs::read(target_root.join("target.bin")).unwrap(),
        b"\0cross-device\xff"
    );
}

#[test]
fn move_relocates_a_product_link_without_following_it() {
    use std::os::unix::fs::MetadataExt;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-product-link");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-product-link-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("target")).unwrap();
    fs::create_dir_all(directory.join("destination")).unwrap();
    fs::create_dir_all(&home).unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"mklink /j link target\nmove link destination\n".to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(!directory.join("link").exists());
    assert!(fs::symlink_metadata(directory.join("destination/link"))
        .unwrap()
        .file_type()
        .is_symlink());
    let moved = fs::symlink_metadata(directory.join("destination/link")).unwrap();
    let host = bat::platform::host_name().unwrap();
    let store = bat::shared_state::StateStore::open_persistent(&home, &host, "links").unwrap();
    let payload = store
        .read(&format!("link-{}-{}", moved.dev(), moved.ino()))
        .unwrap()
        .unwrap();
    assert_eq!(
        i64::from_le_bytes(payload[28..36].try_into().unwrap()),
        moved.ctime_nsec()
    );
}

#[test]
fn move_wildcard_relocates_symlink_entries_without_following_targets() {
    use std::os::unix::fs::symlink;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-link-wildcard");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("destination")).unwrap();
    fs::create_dir_all(directory.join("target-dir")).unwrap();
    fs::write(directory.join("target.txt"), b"target").unwrap();
    fs::write(directory.join("target-dir/inside"), b"inside").unwrap();
    symlink("target.txt", directory.join("a.link")).unwrap();
    symlink("target-dir", directory.join("b.link")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"move *.link destination\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(fs::symlink_metadata(directory.join("destination/a.link"))
        .unwrap()
        .file_type()
        .is_symlink());
    assert!(fs::symlink_metadata(directory.join("destination/b.link"))
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read(directory.join("target.txt")).unwrap(), b"target");
    assert_eq!(
        fs::read(directory.join("target-dir/inside")).unwrap(),
        b"inside"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn move_copies_and_removes_a_directory_across_filesystems() {
    use std::os::unix::fs::MetadataExt;

    let source_root =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-directory-cross-device");
    let target_root = std::path::Path::new("/dev/shm").join("bat-move-directory-cross-device");
    let _ = fs::remove_dir_all(&source_root);
    let _ = fs::remove_dir_all(&target_root);
    fs::create_dir_all(source_root.join("tree/sub")).unwrap();
    fs::create_dir_all(&target_root).unwrap();
    fs::write(source_root.join("tree/a"), b"a").unwrap();
    fs::write(source_root.join("tree/sub/b"), b"b").unwrap();
    assert_ne!(
        fs::metadata(&source_root).unwrap().dev(),
        fs::metadata(&target_root).unwrap().dev()
    );
    let mount = format!("w={}", target_root.display());
    let mut command = bat(&["-m", &mount]);
    command.current_dir(&source_root).env_remove("PROMPT");
    let output = run_piped(command, b"move tree w:\\tree\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"        1 dir(s) moved.\n");
    assert_eq!(output.stderr, "");
    assert!(!source_root.join("tree").exists());
    assert_eq!(fs::read(target_root.join("tree/a")).unwrap(), b"a");
    assert_eq!(fs::read(target_root.join("tree/sub/b")).unwrap(), b"b");
}

#[cfg(target_os = "linux")]
#[test]
fn cross_filesystem_directory_move_preflights_symlinks_before_copying() {
    use std::os::unix::fs::symlink;

    let source_root =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-directory-symlink");
    let target_root = std::path::Path::new("/dev/shm").join("bat-move-directory-symlink");
    let _ = fs::remove_dir_all(&source_root);
    let _ = fs::remove_dir_all(&target_root);
    fs::create_dir_all(source_root.join("tree")).unwrap();
    fs::create_dir_all(&target_root).unwrap();
    fs::write(source_root.join("target"), b"target").unwrap();
    symlink("target", source_root.join("tree/link")).unwrap();
    let mount = format!("w={}", target_root.display());
    let mut command = bat(&["-m", &mount]);
    command.current_dir(&source_root).env_remove("PROMPT");
    let output = run_piped(command, b"move tree w:\\tree\n".to_vec());
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("cannot copy a symlink"));
    assert!(source_root.join("tree/link").symlink_metadata().is_ok());
    assert!(!target_root.join("tree").exists());
}

#[test]
fn move_refuses_existing_target_without_overwriting() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-existing");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("source.txt"), b"source").unwrap();
    fs::write(directory.join("target.txt"), b"target").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"move source.txt target.txt\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.stdout, b"[1]\n");
    assert!(output.stderr.contains("already exists"));
    assert_eq!(fs::read(directory.join("source.txt")).unwrap(), b"source");
    assert_eq!(fs::read(directory.join("target.txt")).unwrap(), b"target");
}

#[test]
fn move_y_overwrites_file_and_moves_directory() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-overwrite-directory");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("destination")).unwrap();
    fs::create_dir_all(directory.join("tree")).unwrap();
    fs::write(directory.join("tree/item"), b"item").unwrap();
    fs::write(directory.join("source.txt"), b"new").unwrap();
    fs::write(directory.join("target.txt"), b"old").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"move /y source.txt target.txt\nmove tree destination\\\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.stderr, "");
    assert_eq!(
        output.stdout,
        b"        1 file(s) moved.\n        1 dir(s) moved.\n[0]\n"
    );
    assert_eq!(fs::read(directory.join("target.txt")).unwrap(), b"new");
    assert_eq!(
        fs::read(directory.join("destination/tree/item")).unwrap(),
        b"item"
    );
}

#[test]
fn move_minus_y_confirms_existing_target() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("move-confirm-overwrite");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("source"), b"new").unwrap();
    fs::write(directory.join("target"), b"old").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"move /-y source target\nN\n".to_vec());
    assert_eq!(output.stdout, b"Overwrite target (Y/N)? ");
    assert_eq!(output.stderr, "");
    assert_eq!(fs::read(directory.join("source")).unwrap(), b"new");
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"old");

    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"move /-y source target\nY\n".to_vec());
    assert_eq!(
        output.stdout,
        b"Overwrite target (Y/N)?         1 file(s) moved.\n"
    );
    assert!(!directory.join("source").exists());
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"new");
}

#[test]
fn move_wildcard_moves_matches_into_existing_directory() {
    let files = [
        ("source/a.txt", "a", 0o644),
        ("source/b.txt", "b", 0o644),
        ("source/keep.bin", "k", 0o644),
        ("destination/.keep", "", 0o644),
    ];
    let output = run_in_directory(
        "move-wildcard",
        &files,
        "move /y source\\*.txt destination\n",
    );
    assert!(output.stdout.ends_with("2 file(s) moved.\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn copy_copies_binary_file_and_replaces_target() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-file");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("destination")).unwrap();
    let bytes = b"first\0\xfflast";
    fs::write(directory.join("Source File.bin"), bytes).unwrap();
    fs::write(directory.join("existing.bin"), b"old").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"copy \"source file.bin\" existing.bin\ncopy existing.bin destination\\\necho [%errorlevel%]\n"
            .to_vec(),
    );
    assert_eq!(
        output.stdout,
        b"        1 file(s) copied.\n        1 file(s) copied.\n[0]\n"
    );
    assert_eq!(output.stderr, "");
    assert_eq!(fs::read(directory.join("existing.bin")).unwrap(), bytes);
    assert_eq!(
        fs::read(directory.join("destination/existing.bin")).unwrap(),
        bytes
    );
}

#[test]
fn copy_accepts_binary_and_overwrite_switches() {
    let output = run_in_directory(
        "copy-switches",
        &[("source.bin", "new", 0o644), ("target.bin", "old", 0o644)],
        "copy /b /y source.bin target.bin\n",
    );
    assert_eq!(output.stdout, "        1 file(s) copied.\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn copy_minus_y_confirms_existing_target() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-confirm-overwrite");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("source"), b"new").unwrap();
    fs::write(directory.join("target"), b"old").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"copy /-y source target\nN\n".to_vec());
    assert_eq!(output.stdout, b"Overwrite target (Y/N)? ");
    assert_eq!(output.stderr, "");
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"old");

    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"copy /-y source target\nY\n".to_vec());
    assert_eq!(
        output.stdout,
        b"Overwrite target (Y/N)?         1 file(s) copied.\n"
    );
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"new");
}

#[test]
fn copy_without_target_uses_current_directory() {
    let files = [("source/item.txt", "item", 0o644)];
    let output = run_in_directory("copy-no-target", &files, "copy source\\item.txt\n");
    assert_eq!(output.stdout, "        1 file(s) copied.\n");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-no-target");
    assert_eq!(fs::read(root.join("item.txt")).unwrap(), b"item");
}

#[test]
fn copy_a_stops_at_and_appends_ctrl_z() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-ascii");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("source"), b"before\x1aafter").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"copy /a source target\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"before\x1a");
}

#[test]
fn copy_concatenates_sources_in_text_or_binary_mode() {
    let files = [("a", "a\x1aignored", 0o644), ("b", "b", 0o644)];
    let text = run_in_directory("copy-plus-text", &files, "copy a+b target\n");
    assert_eq!(text.stdout, "        1 file(s) copied.\n");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-plus-text");
    assert_eq!(fs::read(root.join("target")).unwrap(), b"ab\x1a");

    let binary = run_in_directory("copy-plus-binary", &files, "copy /b a+b target\n");
    assert_eq!(binary.stdout, "        1 file(s) copied.\n");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-plus-binary");
    assert_eq!(fs::read(root.join("target")).unwrap(), b"a\x1aignoredb");
}

#[test]
fn copy_v_verifies_destination() {
    let output = run_in_directory(
        "copy-verify",
        &[("source", "verified", 0o644)],
        "copy /v source target\n",
    );
    assert_eq!(output.stdout, "        1 file(s) copied.\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn tree_external_module_lists_ascii_and_emoji_modes() {
    let files = [
        ("root/file.txt", "x", 0o644),
        ("root/sub/inside.txt", "i", 0o644),
    ];
    let ascii = run_in_directory("tree-ascii", &files, "tree root /a /f\n");
    assert!(ascii.stdout.starts_with("A:\\"));
    assert!(
        ascii.stdout.contains("\\---sub\n") || ascii.stdout.contains("+---sub\n"),
        "{}",
        ascii.stdout
    );
    assert!(ascii.stdout.contains("file.txt\n"));
    assert_eq!(ascii.stderr, "");

    let emoji = run_in_directory("tree-emoji", &files, "tree root /e /f\n");
    assert!(emoji.stdout.starts_with("🖥️ A:\\"));
    let (_, emoji_tree) = emoji.stdout.split_once('\n').unwrap();
    assert_eq!(
        emoji_tree,
        concat!(
            " │ 📄 file.txt\n",
            " │\n",
            " └─📁 sub\n",
            "     📄 inside.txt\n",
            "   \n"
        )
    );
    let ascii_emoji = run_in_directory("tree-ascii-emoji", &files, "tree root /a /e /f\n");
    assert!(ascii_emoji.stdout.contains("+-📁 sub") || ascii_emoji.stdout.contains("`-📁 sub"));
    assert!(ascii_emoji.stdout.contains(": 📄 file.txt"));
    assert_eq!(ascii_emoji.stderr, "");
    assert_eq!(emoji.stderr, "");
}

#[test]
fn tree_emoji_matches_csharp_file_indentation_at_each_level() {
    let files = [
        ("root/child/file.txt", "x", 0o644),
        ("root/child/grand/inner.txt", "i", 0o644),
        ("root/other/file.txt", "o", 0o644),
    ];
    let output = run_in_directory("tree-verticals", &files, "tree root /e /f\n");
    let file_lines = output
        .stdout
        .lines()
        .filter(|line| line.contains("📄"))
        .collect::<Vec<_>>();
    assert!(file_lines.contains(&" │ │ 📄 file.txt"), "{file_lines:?}");
    assert!(
        file_lines.contains(&" │     📄 inner.txt"),
        "{file_lines:?}"
    );
    assert!(file_lines.contains(&"     📄 file.txt"), "{file_lines:?}");
    assert_eq!(output.stderr, "");
}

#[test]
fn tree_emoji_keeps_continuation_when_files_precede_last_child_directory() {
    let files = [
        ("root/only/file-one", "1", 0o644),
        ("root/only/file-two", "2", 0o644),
        ("root/only/out/inside", "i", 0o644),
    ];
    let output = run_in_directory(
        "tree-file-directory-continuation",
        &files,
        "tree root /e /f\n",
    );
    let text = output.stdout.lines().collect::<Vec<_>>();
    let file_one = text
        .iter()
        .position(|line| line.contains("file-one"))
        .unwrap();
    let separator = file_one + 2;
    let out = text
        .iter()
        .position(|line| line.contains("└─📁 out"))
        .unwrap();
    assert_eq!(text[file_one], "   │ 📄 file-one");
    assert_eq!(text[file_one + 1], "   │ 📄 file-two");
    assert_eq!(text[separator], "   │");
    assert_eq!(text[out], "   └─📁 out");
    assert_eq!(output.stderr, "");
}

#[test]
fn tree_external_module_resolves_explicit_name_and_help() {
    let direct = run_in_directory("tree-help", &[], "tree /?\n");
    let explicit = run_in_directory("tree-help-explicit", &[], "tree.exe /?\n");
    assert!(direct
        .stdout
        .starts_with("TREE [drive:][path] [/A] [/F] [/E]\n"));
    assert_eq!(explicit.stdout, direct.stdout);
    assert_eq!(direct.stderr, "");
    assert_eq!(explicit.stderr, "");
}

#[test]
fn tree_hides_dot_entries_and_does_not_follow_symlink_directories() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tree-symlink");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("root/real")).unwrap();
    fs::write(directory.join("root/.hidden"), b"h").unwrap();
    fs::write(directory.join("root/real/inside"), b"i").unwrap();
    std::os::unix::fs::symlink(directory.join("root/real"), directory.join("root/link")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"tree root /a /f\n".to_vec());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains(".hidden"));
    assert!(stdout.contains("\\---link") || stdout.contains("+---link"));
    assert_eq!(stdout.matches("inside").count(), 1);
    assert_eq!(output.stderr, "");
}

#[test]
fn tree_uses_effective_hidden_attribute_from_host() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tree-attrib-hidden");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tree-attrib-hidden-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("root/hidden-dir")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("root/hidden-file"), b"x").unwrap();
    fs::write(directory.join("root/hidden-dir/inside"), b"i").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"attrib +h root\\hidden-file\nattrib +h root\\hidden-dir\ntree root /e /f\n".to_vec(),
    );
    assert!(!output.stdout.contains(&0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("hidden-file"));
    assert!(!stdout.contains("hidden-dir"));
    assert!(!stdout.contains("inside"));
    assert_eq!(output.stderr, "");
}

#[test]
fn xcopy_external_module_copies_recursive_and_empty_directories() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-recursive");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source/sub")).unwrap();
    fs::create_dir_all(directory.join("source/empty")).unwrap();
    fs::write(directory.join("source/a.txt"), b"a").unwrap();
    fs::write(directory.join("source/sub/b.txt"), b"b").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"xcopy source destination /s /e /y\nxcopy source quiet /s /e /q\n".to_vec(),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("a.txt -> A:\\"));
    assert!(stdout.contains("sub\\b.txt -> A:\\"));
    assert!(stdout.contains("        2 File(s) copied\n"), "{}", stdout);
    assert!(stdout.ends_with("        2 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    assert_eq!(fs::read(directory.join("destination/a.txt")).unwrap(), b"a");
    assert_eq!(
        fs::read(directory.join("destination/sub/b.txt")).unwrap(),
        b"b"
    );
    assert!(directory.join("destination/empty").is_dir());
    assert_eq!(fs::read(directory.join("quiet/a.txt")).unwrap(), b"a");
    assert!(directory.join("quiet/empty").is_dir());
}

#[test]
fn xcopy_s_omits_empty_directories_but_e_keeps_them() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-empty-flags");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source/empty")).unwrap();
    fs::create_dir_all(directory.join("source/full")).unwrap();
    fs::write(directory.join("source/full/file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"xcopy source only-s /s /q\nxcopy source with-e /e /q\n".to_vec(),
    );
    assert_eq!(output.stderr, "");
    assert!(!directory.join("only-s/empty").exists());
    assert!(directory.join("only-s/full/file").is_file());
    assert!(directory.join("with-e/empty").is_dir());
    assert!(directory.join("with-e/full/file").is_file());
}

#[test]
fn xcopy_v_uses_shared_copy_verification() {
    let output = run_in_directory(
        "xcopy-verify",
        &[("source/data.bin", "verified\0bytes", 0o644)],
        "xcopy source target /v\n",
    );
    assert_eq!(output.stdout.lines().count(), 2);
    assert!(output.stdout.ends_with("        1 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-verify");
    assert_eq!(
        fs::read(root.join("target/data.bin")).unwrap(),
        b"verified\0bytes"
    );
}

#[test]
fn xcopy_copies_one_wildcard_source_pattern() {
    let output = run_in_directory(
        "xcopy-wildcard",
        &[
            ("source/a.txt", "a", 0o644),
            ("source/b.txt", "b", 0o644),
            ("source/keep.bin", "k", 0o644),
        ],
        "xcopy source\\*.txt destination /q\n",
    );
    assert!(output.stdout.ends_with("        2 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-wildcard");
    assert_eq!(fs::read(root.join("destination/a.txt")).unwrap(), b"a");
    assert_eq!(fs::read(root.join("destination/b.txt")).unwrap(), b"b");
    assert!(!root.join("destination/keep.bin").exists());
}

#[test]
fn xcopy_c_continues_after_a_file_copy_failure() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-continue");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::create_dir_all(directory.join("target/a.txt")).unwrap();
    fs::write(directory.join("source/a.txt"), b"a").unwrap();
    fs::write(directory.join("source/b.txt"), b"b").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"xcopy source\\*.txt target /c /q\n".to_vec());
    assert_eq!(output.status, 1);
    assert!(output.stdout.ends_with(b"        1 File(s) copied\n"));
    assert!(output.stderr.contains("target cannot be replaced"));
    assert_eq!(fs::read(directory.join("target/b.txt")).unwrap(), b"b");
}

#[test]
fn xcopy_omitted_destination_uses_current_directory() {
    let files = [("source/item.txt", "item", 0o644)];
    let output = run_in_directory("xcopy-omitted-target", &files, "xcopy source /q\n");
    assert!(output.stdout.ends_with("        1 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-omitted-target");
    assert_eq!(fs::read(root.join("item.txt")).unwrap(), b"item");
}

#[test]
fn xcopy_accepts_directory_and_full_name_switches() {
    let output = run_in_directory(
        "xcopy-i-f",
        &[("source/item.txt", "item", 0o644)],
        "xcopy source destination /i /f\n",
    );
    assert!(output.stdout.contains("source\\item.txt -> A:\\"));
    assert!(output.stdout.contains("destination\\item.txt"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-i-f");
    assert_eq!(
        fs::read(root.join("destination/item.txt")).unwrap(),
        b"item"
    );
}

#[test]
fn xcopy_i_copies_an_explicit_regular_file_into_a_directory() {
    let output = run_in_directory(
        "xcopy-explicit-file",
        &[("source.txt", "source", 0o644)],
        "xcopy source.txt destination /i /q\n",
    );
    assert!(output.stdout.ends_with("        1 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-explicit-file");
    assert_eq!(
        fs::read(root.join("destination/source.txt")).unwrap(),
        b"source"
    );
}

#[test]
fn xcopy_l_lists_files_without_writes() {
    let output = run_in_directory(
        "xcopy-list-only",
        &[("source/item.txt", "item", 0o644)],
        "xcopy source target /l\n",
    );
    let stdout = output.stdout.as_str();
    assert!(stdout.contains("source\\item.txt -> A:\\"));
    assert!(stdout.ends_with("        0 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-list-only");
    assert!(!root.join("target").exists());
}

#[test]
fn xcopy_h_controls_hidden_files_and_directories() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-hidden");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source/.hidden-dir")).unwrap();
    fs::write(directory.join("source/visible"), b"v").unwrap();
    fs::write(directory.join("source/.hidden"), b"h").unwrap();
    fs::write(directory.join("source/.hidden-dir/inside"), b"i").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"xcopy source normal /e /q\nxcopy source hidden /e /h /q\n".to_vec(),
    );
    assert_eq!(output.stderr, "");
    assert!(directory.join("normal/visible").is_file());
    assert!(!directory.join("normal/.hidden").exists());
    assert!(!directory.join("normal/.hidden-dir").exists());
    assert!(directory.join("hidden/.hidden").is_file());
    assert!(directory.join("hidden/.hidden-dir/inside").is_file());
}

#[test]
fn xcopy_uses_product_hidden_attribute_for_selection() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-attrib-hidden");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-attrib-hidden-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("source/normal"), b"n").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"attrib +h source\\normal\nxcopy source normal /q\nxcopy source hidden /h /q\n".to_vec(),
    );
    assert_eq!(output.stderr, "");
    assert!(!directory.join("normal/normal").exists());
    assert_eq!(fs::read(directory.join("hidden/normal")).unwrap(), b"n");
}

#[test]
fn xcopy_t_copies_structure_without_files() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-tree-only");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source/full/sub")).unwrap();
    fs::create_dir_all(directory.join("source/empty")).unwrap();
    fs::write(directory.join("source/full/file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"xcopy source target /t /e /q\n".to_vec());
    assert_eq!(output.status, 0);
    assert!(output.stdout.ends_with(b"        0 File(s) copied\n"));
    assert!(directory.join("target/full/sub").is_dir());
    assert!(directory.join("target/empty").is_dir());
    assert!(!directory.join("target/full/file").exists());
}

#[test]
fn xcopy_p_confirms_each_selected_file() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-prompt");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::write(directory.join("source/a.txt"), b"a").unwrap();
    fs::write(directory.join("source/b.txt"), b"b").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"xcopy source\\*.txt target /p /q\nY\nN\n".to_vec(),
    );
    assert!(output
        .stdout
        .starts_with(b"Copy a.txt (Y/N)? Copy b.txt (Y/N)? "));
    assert!(output.stdout.ends_with(b"        1 File(s) copied\n"));
    assert_eq!(output.stderr, "");
    assert!(directory.join("target/a.txt").is_file());
    assert!(!directory.join("target/b.txt").exists());
}

#[test]
fn xcopy_w_waits_before_copying() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-wait");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::write(directory.join("source/file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"xcopy source target /w /q\npress-enter\n".to_vec(),
    );
    assert!(output
        .stdout
        .starts_with(b"Press any key to begin copying file(s) "));
    assert!(directory.join("target/file").is_file());
}

#[test]
fn xcopy_minus_y_confirms_only_existing_targets() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-overwrite-prompt");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::create_dir_all(directory.join("target")).unwrap();
    fs::write(directory.join("source/a.txt"), b"new-a").unwrap();
    fs::write(directory.join("source/b.txt"), b"new-b").unwrap();
    fs::write(directory.join("target/a.txt"), b"old-a").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"xcopy source target /-y /q\nN\n".to_vec());
    assert!(output.stdout.starts_with(b"Overwrite A:\\"));
    assert_eq!(fs::read(directory.join("target/a.txt")).unwrap(), b"old-a");
    assert_eq!(fs::read(directory.join("target/b.txt")).unwrap(), b"new-b");
}

#[test]
fn xcopy_minus_y_detects_case_insensitive_existing_target() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xcopy-overwrite-case");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("source")).unwrap();
    fs::create_dir_all(directory.join("target")).unwrap();
    fs::write(directory.join("source/a.txt"), b"new").unwrap();
    fs::write(directory.join("target/A.TXT"), b"old").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"xcopy source target /-y /q\nN\n".to_vec());
    assert!(output.stdout.starts_with(b"Overwrite A:\\"));
    assert_eq!(fs::read(directory.join("target/A.TXT")).unwrap(), b"old");

    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"xcopy source target /y /q\n".to_vec());
    assert!(!output.stdout.starts_with(b"Overwrite A:\\"));
    assert_eq!(fs::read(directory.join("target/A.TXT")).unwrap(), b"new");
}

#[test]
fn prompt_command_sets_resets_and_documents_the_template() {
    let changed = run_in_directory(
        "prompt-command-changed",
        &[],
        "prompt BAT$G$S\nset prompt\n",
    );
    assert_eq!(changed.stdout, "PROMPT=BAT$G$S\n");
    assert_eq!(changed.stderr, "");

    let reset = run_in_directory(
        "prompt-command-reset",
        &[],
        "prompt custom\nprompt\nset prompt\n",
    );
    assert_eq!(reset.stdout, "PROMPT=$P$G\n");
    assert_eq!(reset.stderr, "");

    let help = run_in_directory("prompt-command-help", &[], "prompt /?\n");
    assert!(help.stdout.starts_with("PROMPT [text]\n"));
    assert!(help.stdout.contains("$P"));
    assert!(help.stdout.contains("$G"));
}

#[test]
fn copy_refuses_self_copy_without_truncating_source() {
    let output = run_in_directory(
        "copy-self",
        &[("source.txt", "source", 0o644)],
        "copy source.txt source.txt\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[1]\n");
    assert!(output.stderr.contains("cannot be copied onto itself"));
}

#[test]
fn rename_changes_one_file_or_directory_name_in_place() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-single");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("old-directory")).unwrap();
    fs::write(directory.join("old-name.txt"), b"content").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"ren old-name.txt new-name.txt\nrename old-directory new-directory\necho [%errorlevel%]\n"
            .to_vec(),
    );
    assert_eq!(output.stdout, b"[0]\n");
    assert_eq!(output.stderr, "");
    assert_eq!(
        fs::read(directory.join("new-name.txt")).unwrap(),
        b"content"
    );
    assert!(directory.join("new-directory").is_dir());
}

#[test]
fn rename_rejects_path_targets_and_existing_names() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-errors");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("other")).unwrap();
    fs::write(directory.join("source.txt"), b"source").unwrap();
    fs::write(directory.join("exists.txt"), b"exists").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"ren source.txt other\\target.txt\nren source.txt exists.txt\necho [%errorlevel%]\n"
            .to_vec(),
    );
    assert_eq!(output.stdout, b"[1]\n");
    assert!(output
        .stderr
        .contains("The syntax of the command is incorrect."));
    assert!(output.stderr.contains("Duplicate file name"));
    assert_eq!(fs::read(directory.join("source.txt")).unwrap(), b"source");
}

#[test]
fn rename_substitutes_one_wildcard_pattern() {
    let output = run_in_directory(
        "rename-wildcard",
        &[
            ("a.txt", "a", 0o644),
            ("b.txt", "b", 0o644),
            ("keep.bin", "k", 0o644),
        ],
        "ren *.txt *.doc\n",
    );
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-wildcard");
    assert!(root.join("a.doc").is_file());
    assert!(root.join("b.doc").is_file());
    assert!(root.join("keep.bin").is_file());
}

#[test]
fn md_creates_nested_directory_and_rd_removes_empty_directory() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("md-rd-nested");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"md one\\two\\three\nrd one\\two\\three\nrd one\\two\nrmdir one\necho [%errorlevel%]\n"
            .to_vec(),
    );
    assert_eq!(output.stdout, b"[0]\n");
    assert_eq!(output.stderr, "");
    assert!(!directory.join("one").exists());
}

#[test]
fn rename_changes_only_the_case_of_a_name() {
    let output = run_in_directory(
        "rename-case-only",
        &[("lower.txt", "x", 0o644)],
        "ren lower.txt LOWER.TXT\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-case-only");
    let names = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, ["LOWER.TXT"]);
}

#[test]
fn mklink_h_creates_a_native_hard_link() {
    use std::os::unix::fs::MetadataExt;

    let output = run_in_directory(
        "mklink-hard",
        &[("target.txt", "same", 0o644)],
        "mklink /h link.txt target.txt\n",
    );
    assert_eq!(
        output.stdout,
        "Hardlink created for link.txt <<===>> target.txt\n"
    );
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mklink-hard");
    let link = fs::metadata(root.join("link.txt")).unwrap();
    let target = fs::metadata(root.join("target.txt")).unwrap();
    assert_eq!(link.dev(), target.dev());
    assert_eq!(link.ino(), target.ino());
    assert_eq!(fs::read(root.join("link.txt")).unwrap(), b"same");
}

#[test]
fn mklink_h_refuses_existing_destination_and_unsupported_kinds() {
    let output = run_in_directory(
        "mklink-hard-errors",
        &[
            ("target.txt", "same", 0o644),
            ("existing.txt", "old", 0o644),
        ],
        "mklink /h existing.txt target.txt\nmklink /x link target.txt\n",
    );
    assert_eq!(output.stdout, "");
    assert!(output.stderr.contains("already exists"));
    assert!(output.stderr.contains("syntax of the command"));
    assert_eq!(
        fs::read(
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join("mklink-hard-errors/existing.txt")
        )
        .unwrap(),
        b"old"
    );
}

#[test]
fn mklink_creates_symbolic_links_and_persists_their_kinds() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mklink-symbolic");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mklink-symbolic-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(directory.join("target-dir")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("target.txt"), b"target").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"mklink file-link target.txt\nmklink /d dir-link target-dir\nmklink /j junction target-dir\nren file-link renamed-link\n"
            .to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stderr, "");
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 3);
    for name in ["renamed-link", "dir-link", "junction"] {
        assert!(fs::symlink_metadata(directory.join(name))
            .unwrap()
            .file_type()
            .is_symlink());
    }
    assert_eq!(
        fs::read_link(directory.join("renamed-link")).unwrap(),
        std::path::Path::new("target.txt")
    );
    assert_eq!(
        fs::read_link(directory.join("dir-link")).unwrap(),
        std::path::Path::new("target-dir")
    );
    let host = bat::platform::host_name().unwrap();
    let store = bat::shared_state::StateStore::open_persistent(&home, &host, "links").unwrap();
    assert!(fs::read_dir(store.path()).unwrap().count() >= 4);
    let metadata = fs::symlink_metadata(directory.join("renamed-link")).unwrap();
    let record_name = format!(
        "link-{}-{}",
        std::os::unix::fs::MetadataExt::dev(&metadata),
        std::os::unix::fs::MetadataExt::ino(&metadata)
    );
    let payload = store.read(&record_name).unwrap().unwrap();
    let saved_ctime = i64::from_le_bytes(payload[20..28].try_into().unwrap());
    assert_eq!(
        saved_ctime,
        std::os::unix::fs::MetadataExt::ctime(&metadata)
    );
    let saved_ctime_nsec = i64::from_le_bytes(payload[28..36].try_into().unwrap());
    assert_eq!(
        saved_ctime_nsec,
        std::os::unix::fs::MetadataExt::ctime_nsec(&metadata)
    );
}

#[test]
fn rename_wildcard_relocates_symlink_entry_and_refreshes_metadata() {
    use std::os::unix::fs::MetadataExt;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-link-wildcard");
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rename-link-wildcard-home");
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(directory.join("target"), b"target").unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(&directory)
        .env("HOME", &home)
        .env_remove("PROMPT");
    let output = run_piped(
        command,
        b"mklink source.lnk target\nren *.lnk *.alias\n".to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert!(fs::symlink_metadata(directory.join("source.alias"))
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read(directory.join("target")).unwrap(), b"target");
    let moved = fs::symlink_metadata(directory.join("source.alias")).unwrap();
    let store = bat::shared_state::StateStore::open_persistent(
        &home,
        &bat::platform::host_name().unwrap(),
        "links",
    )
    .unwrap();
    let payload = store
        .read(&format!("link-{}-{}", moved.dev(), moved.ino()))
        .unwrap()
        .unwrap();
    assert_eq!(
        i64::from_le_bytes(payload[28..36].try_into().unwrap()),
        moved.ctime_nsec()
    );
}

#[test]
fn md_creates_multiple_nested_and_quoted_paths() {
    let output = run_in_directory(
        "md-multiple",
        &[],
        "mkdir one\\two \"three folder\" four\\five\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("md-multiple");
    assert!(root.join("one/two").is_dir());
    assert!(root.join("three folder").is_dir());
    assert!(root.join("four/five").is_dir());
}

#[test]
fn rd_refuses_file_nonempty_and_current_directory() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-refuse");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("nonempty")).unwrap();
    fs::write(directory.join("nonempty/file"), b"x").unwrap();
    fs::write(directory.join("file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"rd file\nrd nonempty\nrd .\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.stdout, b"[1]\n");
    assert!(directory.join("nonempty").is_dir());
    assert!(directory.join("file").is_file());
    assert!(!output.stderr.is_empty());
}

#[test]
fn rd_removes_multiple_quoted_and_unquoted_directories() {
    let files = [
        ("one/.keep", "", 0o644),
        ("two folder/.keep", "", 0o644),
        ("three/.keep", "", 0o644),
    ];
    let output = run_in_directory(
        "rd-multiple",
        &files,
        "rmdir /s /q one \"two folder\" three\n",
    );
    assert_eq!(output.stdout, "");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-multiple");
    assert!(!root.join("one").exists());
    assert!(!root.join("two folder").exists());
    assert!(!root.join("three").exists());
}

#[test]
fn rd_refuses_an_ancestor_of_the_current_directory() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-ancestor");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("child")).unwrap();
    let mut command = bat(&[]);
    command
        .current_dir(directory.join("child"))
        .env_remove("PROMPT");
    let output = run_piped(command, b"rd /s /q ..\necho [%errorlevel%]\n".to_vec());
    assert_eq!(output.stdout, b"[1]\n");
    assert!(directory.is_dir());
    assert!(!output.stderr.is_empty());
}

#[test]
fn md_reports_an_existing_target() {
    let output = run_in_directory(
        "md-existing",
        &[("existing/item", "x", 0o644)],
        "md existing\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[1]\n");
    assert!(output.stderr.contains("already exists"));
}

#[test]
fn rd_s_q_removes_a_directory_tree() {
    let files = [("tree/a.txt", "a", 0o644), ("tree/sub/b.txt", "b", 0o644)];
    let output = run_in_directory(
        "rd-recursive",
        &files,
        "rd /s /q tree\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[0]\n");
    assert_eq!(output.stderr, "");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-recursive");
    assert!(!root.join("tree").exists());
}

#[test]
fn rd_s_confirms_before_removing_the_tree() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-confirmation");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("kept")).unwrap();
    fs::write(directory.join("kept/file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"rd /s kept\nN\n".to_vec());
    assert_eq!(output.stdout, b"Remove kept (Y/N)? ");
    assert_eq!(output.stderr, "");
    assert!(directory.join("kept/file").is_file());

    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"rd /s kept\nY\n".to_vec());
    assert_eq!(output.stdout, b"Remove kept (Y/N)? ");
    assert!(!directory.join("kept").exists());
}

#[test]
fn rd_s_confirm_continues_to_multiple_operands() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rd-confirmation-multiple");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("one")).unwrap();
    fs::create_dir_all(directory.join("two")).unwrap();
    fs::write(directory.join("one/file"), b"x").unwrap();
    fs::write(directory.join("two/file"), b"x").unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"rd /s one two\nN\nY\n".to_vec());
    assert_eq!(
        output.stdout,
        b"Remove one (Y/N)? Remove two (Y/N)? "
    );
    assert_eq!(output.stderr, "");
    assert!(directory.join("one").is_dir());
    assert!(!directory.join("two").exists());
}

#[test]
fn copy_wildcard_copies_matches_into_directory() {
    let files = [
        ("source/z.txt", "z", 0o644),
        ("source/a.txt", "a", 0o644),
        ("source/skip.bin", "x", 0o644),
        ("destination/.keep", "", 0o644),
    ];
    let output = run_in_directory(
        "copy-wildcard",
        &files,
        "copy source\\*.txt destination\\\necho [%errorlevel%]\n",
    );
    assert_eq!(
        output.stdout,
        "source\\a.txt\nsource\\z.txt\n        2 file(s) copied.\n[0]\n"
    );
    assert_eq!(output.stderr, "");
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("copy-wildcard");
    assert_eq!(fs::read(directory.join("destination/a.txt")).unwrap(), b"a");
    assert_eq!(fs::read(directory.join("destination/z.txt")).unwrap(), b"z");
}

#[test]
fn copy_wildcard_reports_no_matches() {
    let output = run_in_directory(
        "copy-wildcard-missing",
        &[("destination/.keep", "", 0o644)],
        "copy *.txt destination\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[1]\n");
    assert!(output
        .stderr
        .contains("The system cannot find the file specified."));
}

struct Printed {
    stdout: String,
    stderr: String,
}

#[test]
fn batch_file_gets_its_parameters() {
    let files = [("p.bat", "@echo off\r\necho [%0] [%1] [%~2] [%*]\r\n", 0o644)];
    let output = run_in_directory(
        "batch-parameters",
        &files,
        "p.bat a \"b c\" d\ncall p.bat x\n",
    );
    assert_eq!(
        output.stdout,
        "[p.bat] [a] [b c] [a \"b c\" d]\n[p.bat] [x] [] [x]\n"
    );
}

#[test]
fn batch_parameters_support_drive_path_name_extension_and_full_modifiers() {
    let files = [(
        "p.bat",
        "@echo off\r\n\
echo [%~n0] [%~x0]\r\n\
echo [%~d0] [%~p0]\r\n\
echo [%~f0]\r\n\
echo [%~dp0]\r\n\
echo [%~f1] [%~nx1]\r\n\
call :sub\r\ngoto :eof\r\n:sub\r\necho label=[%~f0]\r\ngoto :eof\r\n",
        0o644,
    )];
    let output = run_in_directory("batch-parameter-modifiers", &files, "p.bat sub\\item.txt\n");
    assert!(output.stdout.contains("[p] [.bat]\n"));
    assert!(output.stdout.contains("[A:] ["));
    assert!(output
        .stdout
        .contains("\\batch-parameter-modifiers\\p.bat]\n"));
    assert!(output
        .stdout
        .contains("\\batch-parameter-modifiers\\sub\\item.txt"));
    assert!(output.stdout.contains("[item.txt]\n"));
    assert!(output
        .stdout
        .lines()
        .any(|line| line.starts_with("label=[A:\\") && line.ends_with("\\p.bat]")));
    assert!(!output.stderr.contains("modifiers"));
}

#[test]
fn path_batch_modifiers_use_the_found_file_but_keep_typed_zero() {
    let files = [(
        "bin/p4.bat",
        "@echo off\r\necho [%0] [%~f0] [%~dp0]\r\n",
        0o644,
    )];
    let output = run_in_directory("batch-path-modifiers", &files, "set PATH=%CD%\\bin\np4\n");
    assert!(
        output.stdout.starts_with("[p4] [A:\\"),
        "stdout={:?} stderr={}",
        output.stdout,
        output.stderr
    );
    assert!(output
        .stdout
        .contains("\\batch-path-modifiers\\bin\\p4.bat]"));
    assert!(output.stdout.contains("\\batch-path-modifiers\\bin\\]\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn path_parameter_modifier_searches_virtual_session_path() {
    let files = [
        ("bin/tool.txt", "tool", 0o644),
        (
            "p.bat",
            "@echo off\r\necho [%~$PATH:1] [%~dp$PATH:1] [%~nx$PATH:1]\r\n",
            0o644,
        ),
    ];
    let output = run_in_directory(
        "batch-path-search-modifier",
        &files,
        "set PATH=%CD%\\bin\np.bat tool.txt\n",
    );
    assert!(output
        .stdout
        .contains("\\batch-path-search-modifier\\bin\\tool.txt]"));
    assert!(output
        .stdout
        .contains("\\batch-path-search-modifier\\bin\\]"));
    assert!(output.stdout.ends_with("[tool.txt]\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn z_parameter_modifier_reports_file_size() {
    let files = [
        ("sized.bin", "1234567", 0o644),
        ("p.bat", "@echo off\r\necho [%~z1] [%~z2]\r\n", 0o644),
    ];
    let output = run_in_directory(
        "batch-size-modifier",
        &files,
        "p.bat sized.bin missing.bin\n",
    );
    assert_eq!(output.stdout, "[7] []\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn exit_b_leaves_only_the_batch_file() {
    let files = [
        (
            "e.bat",
            "@echo off\r\nexit /b 4 & echo not reached\r\necho not reached\r\n",
            0o644,
        ),
        ("k.bat", "@echo off\r\nexit /b\r\n", 0o644),
    ];
    let script = "e.bat\necho [%errorlevel%]\ncall k.bat\necho [%errorlevel%]\n";
    let output = run_in_directory("batch-exit-b", &files, script);
    assert_eq!(output.stdout, "[4]\n[4]\n");
}

#[test]
fn exit_b_wraps_numeric_status_and_defaults_invalid_text_to_zero() {
    let files = [
        ("overflow.bat", "@echo off\r\nexit /b 2147483648\r\n", 0o644),
        (
            "invalid.bat",
            "@echo off\r\ntype missing\r\nexit /b invalid\r\n",
            0o644,
        ),
    ];
    let output = run_in_directory(
        "exit-b-status",
        &files,
        "overflow.bat\necho [%errorlevel%]\ninvalid.bat\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[-2147483648]\n[0]\n");
    assert!(output
        .stderr
        .contains("system cannot find the path specified"));
}

#[test]
fn exit_b_rejects_quoted_and_oversized_decimal_status() {
    let files = [
        (
            "p.bat",
            "@echo off\r\n\
exit /b \"7\"\r\n",
            0o644,
        ),
        (
            "q.bat",
            "@echo off\r\n\
exit /b 999999999999999999999999999999\r\n",
            0o644,
        ),
    ];
    let output = run_in_directory(
        "exit-b-invalid-status",
        &files,
        "type missing\np.bat\necho [%errorlevel%]\ntype missing\nq.bat\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[0]\n[0]\n");
    assert_eq!(output.stderr.matches("system cannot find").count(), 2);
}

#[test]
fn batch_file_without_exit_keeps_the_last_status_and_variables() {
    let files = [(
        "s.bat",
        "@echo off\r\nset made=in batch\r\nexit /b 2\r\nset made=late\r\n",
        0o644,
    )];
    let output = run_in_directory(
        "batch-variables",
        &files,
        "s.bat\necho [%made%] [%errorlevel%]\n",
    );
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
fn call_reaches_one_hundred_fifty_batch_frames() {
    const DEPTH: usize = 150;
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("call-depth-150");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    for index in 0..DEPTH {
        let text = if index + 1 == DEPTH {
            "@echo off\r\necho DEPTH-REACHED\r\n".to_owned()
        } else {
            format!("@echo off\r\ncall b{}.bat\r\n", index + 1)
        };
        fs::write(directory.join(format!("b{index}.bat")), text).unwrap();
    }
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(command, b"b0.bat\n".to_vec());
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(output.stdout, b"DEPTH-REACHED\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn executable_file_with_a_batch_name_is_still_a_batch_file() {
    let files = [("n.bat", "#!/usr/bin/env bat\n@echo [%1]\n", 0o755)];
    let output = run_in_directory("batch-native", &files, "n.bat x\n");
    assert!(output.stdout.contains("[x]"), "{}", output.stdout);
}

#[test]
fn unsupported_batch_features_are_reported() {
    let files = [("m.bat", "@echo off\r\necho after\r\n", 0o644)];
    let output = run_in_directory("batch-unsupported", &files, "m.bat\ncall :label\n");
    assert_eq!(output.stdout, "after\n");
    assert!(output.stderr.contains("label"), "{}", output.stderr);
}

#[test]
fn setlocal_outside_a_batch_file_changes_nothing() {
    let output = run_in_directory(
        "setlocal-prompt",
        &[],
        "set v=1\nsetlocal\nset v=2\nendlocal\necho [%v%]\n",
    );
    assert_eq!(output.stdout, "[2]\n");
}

#[test]
fn setlocal_delayed_expansion_ends_with_the_batch_file() {
    let files = [(
        "d.bat",
        "@echo off\r\nsetlocal enabledelayedexpansion\r\nset v=1\r\necho [!v!]\r\n",
        0o644,
    )];
    let output = run_in_directory("setlocal-delayed", &files, "d.bat\nset w=2\necho [!w!]\n");
    assert_eq!(output.stdout, "[1]\n[!w!]\n");
}

#[test]
fn setlocal_restores_the_current_directory() {
    let files = [
        ("d.bat", "@echo off\r\nsetlocal\r\ncd sub\r\n", 0o644),
        ("sub/keep", "", 0o644),
    ];
    let output = run_in_directory(
        "setlocal-directory",
        &files,
        "d.bat\ncd sub\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[0]\n", "{}", output.stderr);
}

#[test]
fn shift_reaches_parameters_beyond_the_ninth() {
    let files = [(
        "s.bat",
        "@echo off\r\nshift\r\nshift\r\necho [%1] [%9]\r\n",
        0o644,
    )];
    let output = run_in_directory("shift-ninth", &files, "s.bat 1 2 3 4 5 6 7 8 9 10 11\n");
    assert_eq!(output.stdout, "[3] [11]\n");
}

#[test]
fn shift_help_does_not_shift_batch_parameters() {
    let files = [(
        "s.bat",
        "@echo off\r\nshift /?\r\necho [%1] [%2]\r\n",
        0o644,
    )];
    let output = run_in_directory("shift-help", &files, "s.bat first second\n");
    assert!(output.stdout.starts_with("SHIFT [/n]\n"));
    assert!(output.stdout.ends_with("[first] [second]\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn shift_boundaries_keep_percent_star_stable() {
    let files = [(
        "s.bat",
        "@echo off\r\nshift /0\r\necho [%0] [%1] [%*]\r\nshift /2\r\necho [%0] [%1] [%2] [%*]\r\nshift /9\r\necho [%0] [%1] [%2] [%*]\r\n",
        0o644,
    )];
    let output = run_in_directory("shift-boundaries", &files, "s.bat a b c d\n");
    assert_eq!(
        output.stdout,
        "[a] [b] [a b c d]\n[a] [b] [d] [a b c d]\n[a] [b] [d] [a b c d]\n"
    );
    assert_eq!(output.stderr, "");
}

#[test]
fn shift_exhaustion_does_not_cross_call_argument_frames() {
    let files = [(
        "s.bat",
        "@echo off\r\n\
call :inner x y\r\n\
echo caller=[%0] [%1] [%2] [%*]\r\n\
goto :eof\r\n\
:inner\r\n\
shift\r\nshift\r\nshift\r\nshift\r\n\
echo inner=[%0] [%1] [%2] [%*]\r\n\
goto :eof\r\n",
        0o644,
    )];
    let output = run_in_directory("shift-exhausted-frames", &files, "s.bat first second\n");
    assert_eq!(
        output.stdout,
        "inner=[] [] [] [x y]\n\
caller=[s.bat] [first] [second] [first second]\n"
    );
    assert_eq!(output.stderr, "");
}

#[test]
fn invalid_shift_option_reports_error_without_shifting() {
    let files = [(
        "s.bat",
        "@echo off\r\nshift /x\r\necho [%errorlevel%] [%1] [%2]\r\n",
        0o644,
    )];
    let output = run_in_directory("shift-invalid", &files, "s.bat first second\n");
    assert_eq!(output.stdout, "[1] [first] [second]\n");
    assert_eq!(output.stderr, "Invalid parameter to SHIFT command\n");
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
    assert!(
        output
            .stderr
            .contains("cannot find the batch label specified - nope"),
        "{}",
        output.stderr
    );
}

#[test]
fn call_command_expands_percent_environment_a_second_time() {
    let batch = "@echo off\r\nset v=expanded\r\ncall echo %%v%%\r\n";
    let output = run_in_directory(
        "call-second-expansion",
        &[("c.bat", batch, 0o644)],
        "c.bat\n",
    );
    assert_eq!(output.stdout, "expanded\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn call_missing_target_keeps_the_calling_batch_running() {
    let files = [(
        "caller.bat",
        "@echo off\r\ncall absent-command\r\necho [%errorlevel%] after\r\n",
        0o644,
    )];
    let output = run_in_directory("call-missing-target", &files, "caller.bat\n");
    assert_eq!(output.stdout, "[9009] after\n");
    assert!(output
        .stderr
        .contains("'absent-command' is not recognized as an internal or external command"));
}

#[test]
fn call_command_preserves_quoted_text_and_redirection() {
    let files = [(
        "caller.bat",
        "@echo off\r\ncall echo \"x y\" ^> out.txt\r\necho after\r\n",
        0o644,
    )];
    let output = run_in_directory("call-redirection", &files, "caller.bat\n");
    assert_eq!(output.stdout, "after\n");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("call-redirection");
    assert_eq!(fs::read(root.join("out.txt")).unwrap(), b"\"x y\" \n");
    assert_eq!(output.stderr, "");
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
    assert_eq!(
        output.stdout, "file\ndirectory\nmissing\nnot-missing\n",
        "{}",
        output.stderr
    );
}

#[test]
fn if_exist_matches_shared_wildcard_entries() {
    use std::os::unix::fs::symlink;

    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("if-exist-wildcard");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("folder")).unwrap();
    fs::write(directory.join("a.txt"), b"a").unwrap();
    symlink("a.txt", directory.join("link.log")).unwrap();
    let mut command = bat(&[]);
    command.current_dir(&directory).env_remove("PROMPT");
    let output = run_piped(
        command,
        b"if exist *.txt echo file-match\r\n\
if exist fol* echo directory-match\r\n\
if exist *.log echo link-match\r\n\
if exist *.none echo no-match\r\n"
            .to_vec(),
    );
    assert_eq!(output.stdout, b"file-match\ndirectory-match\nlink-match\n");
    assert_eq!(output.stderr, "");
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
fn ordinary_for_expands_wildcards_and_keeps_literal_items() {
    let files = [
        ("for-wild/z.txt", "z", 0o644),
        ("for-wild/a.txt", "a", 0o644),
        ("for-wild/other.bin", "x", 0o644),
    ];
    let output = run_in_directory(
        "ordinary-for-wildcard",
        &files,
        "for %i in (literal for-wild\\*.txt nope*.txt) do echo [%i]\n",
    );
    assert_eq!(
        output.stdout,
        "[literal]\n[for-wild\\a.txt]\n[for-wild\\z.txt]\n"
    );
    assert_eq!(output.stderr, "");
}

#[test]
fn for_path_modifiers_expand_virtual_path_components() {
    let output = run_in_directory(
        "for-path-modifiers",
        &[("source/name.txt", "x", 0o644)],
        "for %i in (source\\*.txt) do echo [%~nxi] [%~di%~pi] [%~fi]\n",
    );
    let text = &output.stdout;
    assert!(text.contains("name.txt"));
    assert!(text.contains("[A:"));
    assert!(text.contains("\\source\\"), "{text}");
    assert!(text.contains("A:\\"));
    assert_eq!(output.stderr, "");
}

#[test]
fn plain_if_body_owns_following_operator() {
    let output = run_in_directory(
        "if-plain-body",
        &[],
        "if 1==1 echo yes & echo after\nif 1==2 echo no & echo skipped\n",
    );
    assert_eq!(output.stdout, "yes \nafter\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn for_runs_grouped_and_nested_bodies() {
    let output = run_in_directory(
        "for-grouped-nested",
        &[],
        "for %i in (a b) do (echo [%i])\nfor %i in (x y) do for %j in (1 2) do echo [%i%j]\n",
    );
    assert_eq!(output.stdout, "[a]\n[b]\n[x1]\n[x2]\n[y1]\n[y2]\n");
    assert_eq!(output.stderr, "");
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
    let output = run_in_directory("for-r", &files, "for /r d %i in (*.txt) do echo [%i]\n");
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
    assert_eq!(
        output.stdout, "[; ordinary]\n[value]\n",
        "{}",
        output.stderr
    );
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
fn for_f_usebackq_reads_a_quoted_file_name() {
    let files = [("name with space.txt", "one two\n", 0o644)];
    let output = run_in_directory(
        "for-f-usebackq",
        &files,
        "for /f \"usebackq tokens=1,2\" %i in (\"name with space.txt\") do echo [%i][%j]\n",
    );
    assert_eq!(output.stdout, "[one][two]\n", "{}", output.stderr);
}

#[test]
fn goto_covers_malformed_and_trailing_word_forms() {
    let files = [(
        "trailing.bat",
        "@echo off\r\ngoto one two\r\necho skipped\r\n:one\r\necho selected\r\n",
        0o644,
    )];
    let output = run_in_directory("goto-malformed", &files, "trailing.bat\n");
    assert_eq!(output.stdout, "selected\n");
    assert_eq!(output.stderr, "");

    let outside = run_in_directory(
        "goto-outside-malformed",
        &[],
        "goto nowhere & echo after\necho [%errorlevel%]\ngoto\necho [%errorlevel%]\n",
    );
    assert_eq!(outside.stdout, "after\n[0]\n[1]\n");
    assert_eq!(outside.stderr, "");
}

#[test]
fn for_f_executes_a_single_quoted_bat_command_source() {
    let output = run_in_directory(
        "for-f-command",
        &[],
        "for /f \"tokens=1,2\" %i in ('echo hello world') do echo [%i] [%j]\n",
    );
    assert_eq!(output.stdout, "[hello] [world]\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn for_f_supports_string_and_backquote_sources_with_usebackq() {
    let output = run_in_directory(
        "for-f-source-matrix",
        &[],
        "for /f %i in (\"hello world\") do echo [%i]\n\
for /f \"usebackq\" %i in ('literal words') do echo [%i]\n\
for /f \"usebackq tokens=2\" %i in (`echo command words`) do echo [%i]\n",
    );
    assert_eq!(output.stdout, "[hello]\n[literal]\n[words]\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn for_f_reports_a_missing_file_with_status_two() {
    let output = run_in_directory(
        "for-f-missing",
        &[],
        "for /f %i in (nope.txt) do echo skipped\necho [%errorlevel%]\n",
    );
    assert_eq!(output.stdout, "[2]\n");
    assert_eq!(output.stderr, "The system cannot find the file nope.txt.\n");
}

#[test]
fn batch_for_uses_double_percent_variables() {
    let files = [(
        "loop.bat",
        "@echo off\r\nfor %%i in (a b) do echo [%%i][%%I]& echo [z]\r\n",
        0o644,
    )];
    let output = run_in_directory("for-batch", &files, "loop.bat\n");
    assert_eq!(
        output.stdout, "[a][%I]\n[z]\n[b][%I]\n[z]\n",
        "{}",
        output.stderr
    );
    assert_eq!(output.stderr, "");
}

#[test]
fn goto_a_missing_label_ends_the_batch_file() {
    let files = [(
        "m.bat",
        "@echo off\r\ngoto nowhere\r\necho not reached\r\n",
        0o644,
    )];
    let output = run_in_directory("goto-missing", &files, "m.bat\necho [%errorlevel%]\n");
    assert_eq!(output.stdout, "[1]\n");
    assert!(
        output
            .stderr
            .contains("cannot find the batch label specified - nowhere"),
        "{}",
        output.stderr
    );
}

#[test]
fn goto_uses_first_duplicate_and_can_jump_backwards_once() {
    let batch = b"@echo off\r\ngoto first\r\n:first\r\necho first\r\ngoto repeat\r\n:first\r\necho duplicate\r\ngoto :eof\r\n:repeat\r\necho repeat\r\nif defined DONE goto :eof\r\nset DONE=1\r\ngoto repeat\r\n";
    let output = run_in_directory(
        "goto-duplicates",
        &[("g.bat", std::str::from_utf8(batch).unwrap(), 0o644)],
        "g.bat\n",
    );
    assert_eq!(output.stdout, "first\nrepeat\nrepeat\n");
    assert_eq!(output.stderr, "");
}
