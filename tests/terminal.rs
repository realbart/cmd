//! `bat` on a terminal: its prompt and what the terminal looks like afterwards.

mod common;

use common::{bat, run_piped, Terminal};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

#[test]
fn prompt_runs_linux_commands_and_exits() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut process = terminal.start(prompting_bat());

    terminal.expect("PROMPT> ");
    // The carets keep the typed line from matching what the commands print.
    terminal.type_keys("uname & echo SUM-^42\r");
    terminal.expect("Linux");
    terminal.expect("SUM-42");
    terminal.type_keys("test -t 0 && test -t 1 && echo TTY-^OK\r");
    terminal.expect("TTY-OK");

    // Ctrl+C ends the program and leaves `bat` running.
    terminal.type_keys("echo ST^ART & sleep 30\r");
    terminal.expect("\r\nSTART");
    thread::sleep(Duration::from_millis(200));
    terminal.type_keys("\x03");
    terminal.expect("PROMPT> ");
    // At the prompt, Ctrl+C starts a new line.
    thread::sleep(Duration::from_millis(200));
    terminal.type_keys("\x03");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo STILL-^HERE\r");
    terminal.expect("STILL-HERE");

    // It ends all parts of a pipe too.
    terminal.type_keys("sh -c \"echo U^P >&2; exec sleep 30\" | cat\r");
    terminal.expect("\r\nU^P");
    thread::sleep(Duration::from_millis(200));
    terminal.type_keys("\x03");
    terminal.expect("PROMPT> ");
    // A pipe that changed the terminal leaves it as it was.
    terminal.type_keys("sh -c \"stty raw </dev/tty\" | cat\r");
    terminal.expect("PROMPT> ");

    terminal.type_keys("exit 7\r");
    assert_eq!(process.exit_code(), Some(7));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn prompt_shows_the_directory_and_asks_for_the_rest_of_a_command() {
    let mut terminal = Terminal::open();
    let mut command = bat(&[]);
    command.env_remove("PROMPT").current_dir("/tmp");
    let mut process = terminal.start(command);

    terminal.expect("A:\\tmp>");
    terminal.type_keys("(echo IN-^BLOCK\r");
    terminal.expect("More? ");
    terminal.type_keys(")\r");
    terminal.expect("IN-BLOCK");
    terminal.expect("A:\\tmp>");
    terminal.type_keys("\x04");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn interactive_start_shows_the_build_version() {
    let output = run_piped(bat(&["--version"]), Vec::new());
    let version = std::str::from_utf8(&output.stdout).unwrap().trim();
    let version = version.strip_prefix("bat ").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("LC_ALL", "C.UTF-8");
    let mut process = terminal.start(command);
    terminal.expect(&format!("🦇 Bat {version}"));
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[cfg(target_os = "linux")]
#[test]
fn ascii_locale_uses_an_ascii_startup_bat() {
    let output = run_piped(bat(&["--version"]), Vec::new());
    let version = std::str::from_utf8(&output.stdout).unwrap().trim();
    let version = version.strip_prefix("bat ").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("LC_ALL", "C").env("LC_CTYPE", "C.UTF-8");
    let mut process = terminal.start(command);
    terminal.expect(&format!(r"(|\^-.-^/|) Bat {version}"));
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

fn prompting_bat() -> Command {
    let mut command = bat(&[]);
    command.env("PROMPT", "PROMPT$G ");
    command
}

#[test]
fn keep_open_runs_the_command_and_then_prompts() {
    let mut terminal = Terminal::open();
    let mut command = bat(&["-k", "echo FIRST-2"]);
    command.env("PROMPT", "PROMPT$G ");
    let mut process = terminal.start(command);
    terminal.expect("FIRST-2");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 6\r");
    assert_eq!(process.exit_code(), Some(6));
}

#[test]
fn quiet_session_shows_no_prompt_until_echo_is_switched_on() {
    let mut terminal = Terminal::open();
    let mut command = bat(&["-q"]);
    command.env("PROMPT", "PROMPT$G ");
    let mut process = terminal.start(command);
    terminal.type_keys("echo FI^RST\r");
    terminal.expect("FIRST");
    terminal.type_keys("echo on\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 2\r");
    assert_eq!(process.exit_code(), Some(2));
    assert!(!terminal.unread().contains("PROMPT"), "a prompt was shown while echo was off");
}

#[test]
fn terminal_settings_are_restored_after_a_command() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    for (script, expected) in [
        ("stty raw -echo", 0),
        ("sh -c \"stty raw -echo; kill -KILL $$\"", 137),
    ] {
        let mut process = terminal.start(bat(&["-c", script]));
        assert_eq!(process.exit_code(), Some(expected), "{script}");
        assert_eq!(terminal.settings(), before, "{script}");
    }

    let mut process =
        terminal.start(bat(&["/bin/sh", "-c", "stty raw -echo; kill -KILL $$"]));
    assert_eq!(process.exit_code(), Some(137));
    assert_eq!(terminal.settings(), before);

    // A killed interactive shell still owns the terminal's foreground.
    let mut command = prompting_bat();
    command.env("PS1", "SH> ").env_remove("ENV");
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("sh -i\r");
    terminal.expect("SH> ");
    terminal.type_keys("kill -KILL $$\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(137));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn keep_command_restores_terminal_before_its_prompt() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut command = bat(&["-k", "stty raw -echo"]);
    command.env("PROMPT", "PROMPT$G ");
    let mut process = terminal.start(command);

    terminal.expect("PROMPT> ");
    assert_eq!(terminal.settings(), before);
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn requested_signal_status_survives_a_child_handler() {
    const SCRIPT: &str = r#"trap 'exit 0' HUP TERM; printf 'READY\n'; while :; do :; done"#;
    const COMMAND: &str = r#"sh -c "trap 'exit 0' HUP TERM; printf 'READY\n'; while :; do :; done""#;
    let routes: [(&str, &[&str]); 3] = [
        ("direct program", &["/bin/sh", "-c", SCRIPT]),
        ("-c", &["-c", COMMAND]),
        ("-k", &["-k", COMMAND]),
    ];
    let mut failures = Vec::new();

    for (route, arguments) in routes {
        for signal in [libc::SIGHUP, libc::SIGTERM] {
            let mut terminal = Terminal::open();
            let mut process = terminal.start(bat(arguments));
            terminal.expect("READY");

            process.signal(signal);
            let actual = process.exit_code();
            let expected = 128 + signal;
            if actual != Some(expected) {
                failures.push(format!(
                    "{route} after signal {signal}: expected {expected}, got {actual:?}"
                ));
            }
        }
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn redirected_command_restores_terminal_before_waiting_command() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut process = terminal.start_with_stdin(prompting_bat(), Stdio::piped());
    let mut input = process.0.stdin.take().unwrap();
    input
        .write_all(
            b"sh -c \"stty raw -echo </dev/tty\" < /dev/null & sh -c \"printf WAIT; IFS= read -r line </dev/tty; printf DONE\"\n",
        )
        .unwrap();
    drop(input);

    terminal.expect("WAIT");
    let during_wait = terminal.settings();
    terminal.type_keys("line\n");
    terminal.expect("DONE");

    assert_eq!(process.exit_code(), Some(0));
    assert_eq!(
        during_wait, before,
        "terminal must be restored before the next command"
    );
    assert_eq!(terminal.settings(), before);
}

#[test]
fn terminal_settings_are_restored_after_a_killed_program_with_redirected_bat_stdin() {
    let terminal = Terminal::open();
    let before = terminal.settings();
    let command = bat(&["/bin/sh", "-c", "stty raw -echo </dev/tty; kill -KILL $$"]);
    let mut process = terminal.start_with_stdin(command, Stdio::null());

    assert_eq!(process.exit_code(), Some(128 + libc::SIGKILL));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn pipeline_restores_terminal_before_following_command() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut process = terminal.start(prompting_bat());
    terminal.expect("PROMPT> ");

    terminal.type_keys(
        "sh -c \"stty raw -echo </dev/tty\" | cat & sh -c \"printf W; printf AIT; read -r line; printf D; printf ONE\"\r",
    );
    terminal.expect("WAIT");
    let during_wait = terminal.settings();
    terminal.type_keys("line\r\n");
    terminal.expect("DONE");
    terminal.expect("PROMPT> ");

    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
    assert_eq!(during_wait, before, "pipeline must restore the terminal before the next command");
    assert_eq!(terminal.settings(), before);
}

#[test]
fn terminal_settings_are_restored_after_executable_text_is_killed() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("terminal-text");
    fs::create_dir_all(&directory).unwrap();
    let program = directory.join("terminal-probe");
    fs::write(&program, b"stty raw -echo\nkill -KILL $$\n").unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();

    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut command = prompting_bat();
    command.current_dir(&directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("terminal-probe\r");
    terminal.expect("PROMPT> ");
    assert_eq!(terminal.settings(), before);
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(128 + libc::SIGKILL));
    assert_eq!(terminal.settings(), before);
}
