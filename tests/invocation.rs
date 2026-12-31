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
    fs::create_dir_all(directory.join("home")).unwrap();
    fs::write(directory.join("visible.txt"), b"visible").unwrap();
    let mut command = bat(&[]);
    command
        .args([
            "-m",
            &format!("c={}", directory.display()),
            "-m",
            "c:\\home=",
            "-q",
            "-c",
            "dir /b c:\\",
        ])
        .env_remove("PROMPT")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = run_piped(command, Vec::new());
    assert_eq!(output.stdout, b"visible.txt\n");
    assert_eq!(output.stderr, "");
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
        b"del\ndel missing.txt\ndel keep\necho [%errorlevel%]\n".to_vec(),
    );
    assert_eq!(output.stdout, b"[1]\n");
    assert!(output
        .stderr
        .contains("The syntax of the command is incorrect."));
    assert!(output
        .stderr
        .contains("The system cannot find the path specified."));
    assert!(directory.join("keep").is_dir());
}

#[test]
fn del_wildcard_deletes_matching_regular_files_only() {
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
    assert!(directory.join("link.txt").symlink_metadata().is_ok());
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
