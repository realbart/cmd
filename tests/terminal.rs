//! `bat` on a terminal: its prompt and what the terminal looks like afterwards.

mod common;

use common::{bat, Terminal};
use std::process::Command;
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

    terminal.expect("/tmp>");
    terminal.type_keys("(echo IN-^BLOCK\r");
    terminal.expect("More? ");
    terminal.type_keys(")\r");
    terminal.expect("IN-BLOCK");
    terminal.expect("/tmp>");
    terminal.type_keys("\x04");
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
