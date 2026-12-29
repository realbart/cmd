//! `bat` on a terminal: the interactive shell and what the terminal looks like afterwards.

mod common;

use common::{bat, Terminal};
use std::thread;
use std::time::Duration;

#[test]
fn prompt_runs_linux_commands_and_exits() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut command = bat(&[]);
    command.env("PS1", "PROMPT> ").env_remove("ENV");
    let mut process = terminal.start(command);

    terminal.expect("PROMPT> ");
    terminal.type_keys("uname; echo SUM-$((40+2))\r");
    terminal.expect("Linux");
    terminal.expect("SUM-42");
    terminal.type_keys("test -t 0 && test -t 1 && echo TTY-$?\r");
    terminal.expect("TTY-0");

    // Ctrl+C ends the program and leaves the shell and `bat` running.
    terminal.type_keys("echo ST''ART; sleep 30\r");
    terminal.expect("\r\nSTART");
    thread::sleep(Duration::from_millis(200));
    terminal.type_keys("\x03");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo STATUS-$?\r");
    terminal.expect("STATUS-130");

    terminal.type_keys("exit 7\r");
    assert_eq!(process.exit_code(), Some(7));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn keep_open_runs_the_command_and_then_prompts() {
    let mut terminal = Terminal::open();
    let mut process = terminal.start(bat(&["-k", "echo FIRST-$((1+1))"]));
    terminal.expect("FIRST-2");
    terminal.type_keys("exit 6\r");
    assert_eq!(process.exit_code(), Some(6));
}

#[test]
fn terminal_settings_are_restored_after_a_command() {
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    for (script, expected) in [
        ("stty raw -echo", 0),
        ("stty raw -echo; kill -KILL $$", 137),
    ] {
        let mut process = terminal.start(bat(&["-c", script]));
        assert_eq!(process.exit_code(), Some(expected), "{script}");
        assert_eq!(terminal.settings(), before, "{script}");
    }

    // A killed interactive shell still owns the terminal's foreground.
    let mut command = bat(&[]);
    command.env("PS1", "PROMPT> ").env_remove("ENV");
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("kill -KILL $$\r");
    assert_eq!(process.exit_code(), Some(137));
    assert_eq!(terminal.settings(), before);
}
