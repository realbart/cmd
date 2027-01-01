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
fn prompt_tab_does_not_append_a_directory_backslash() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-directory-tab");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("folder")).unwrap();
    fs::write(directory.join("folder/inside"), b"INSIDE\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("type fol\t");
    terminal.expect("type folder");
    assert!(
        !terminal.unread().starts_with('\\'),
        "Tab must not append a directory backslash"
    );
    terminal.type_keys("\\inside\r");
    terminal.expect("INSIDE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_right_and_f1_copy_the_next_template_character() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-right-template");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo TEMPLATE\r");
    terminal.expect("TEMPLATE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("ech\x1b[C");
    terminal.expect("echo");
    terminal.type_keys("\x1bOP TEMPLATE\r");
    terminal.expect("TEMPLATE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_overstrike_replaces_an_existing_template_position() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-overstrike-template");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo 123\r");
    terminal.expect("123");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x1b[D\x1b[DX\r");
    terminal.expect("echo 1X3");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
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
fn prompt_command_changes_the_next_interactive_prompt_and_resets_it() {
    let mut terminal = Terminal::open();
    let mut command = bat(&[]);
    command.env_remove("PROMPT").current_dir("/tmp");
    let mut process = terminal.start(command);

    terminal.expect("A:\\tmp>");
    terminal.type_keys("prompt BAT$G$S\r");
    terminal.expect("BAT> ");
    terminal.type_keys("prompt\r");
    terminal.expect("A:\\tmp>");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_recalls_a_previous_command_with_up_arrow() {
    let mut terminal = Terminal::open();
    let mut process = terminal.start(prompting_bat());
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo HISTORY-^ONE\r");
    terminal.expect("HISTORY-ONE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A");
    terminal.expect("echo HISTORY-^ONE");
    terminal.type_keys("\r");
    terminal.expect("HISTORY-ONE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x1b[Bexit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_completes_command_and_file_names_with_tab() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-completion");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("completed.txt"), b"COMPLETED-CONTENT\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("ec\tAUTO-COMMAND\r");
    terminal.expect("AUTO-COMMAND");
    terminal.expect("PROMPT> ");
    terminal.type_keys("type comp\t\r");
    terminal.expect("COMPLETED-CONTENT");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_tab_cycles_first_and_next_alphabetical_file_entries() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-tab-cycle");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("alpha one.txt"), b"ALPHA\n").unwrap();
    fs::write(directory.join("beta.txt"), b"BETA\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("type \t");
    terminal.expect("type \"alpha one.txt\" ");
    terminal.type_keys("\t");
    terminal.expect("type beta.txt ");
    terminal.type_keys("\r");
    terminal.expect("BETA");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_f7_lists_history_and_moves_its_selection() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-f7-history");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo FIRST-^ENTRY\r");
    terminal.expect("FIRST-ENTRY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo SECOND-^ENTRY\r");
    terminal.expect("SECOND-ENTRY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[18~");
    terminal.expect("  0: echo FIRST-^ENTRY");
    terminal.expect("\x1b[35;47m");
    terminal.expect(" \u{25b8} 1: echo SECOND-^ENTRY");
    terminal.type_keys("\x1b[A\r");
    terminal.expect(" \u{25b8} 0: echo FIRST-^ENTRY");
    terminal.expect("FIRST-ENTRY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_f7_preserves_scrollback_and_redraws_only_the_open_picker() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-f7-scrollback");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo FIRST-^ENTRY\r");
    terminal.expect("FIRST-ENTRY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo SECOND-^ENTRY\r");
    terminal.expect("SECOND-ENTRY");
    terminal.expect("PROMPT> ");

    terminal.type_keys("\x1b[18~");
    let opened = terminal.expect_capture(" \u{25b8} 1: echo SECOND-^ENTRY");
    assert!(
        !opened.contains("\x1b[3A\r\x1b[J"),
        "opening F7 must preserve terminal output above the prompt"
    );

    terminal.type_keys("\x1b[A");
    let moved = terminal.expect_capture(" \u{25b8} 0: echo FIRST-^ENTRY");
    assert!(
        moved.contains("\x1b[3A\r\x1b[J"),
        "moving the selection must redraw the existing picker in place"
    );
    terminal.type_keys("\r");
    terminal.expect("FIRST-ENTRY");
    terminal.expect("PROMPT> ");

    terminal.type_keys("\x1b[18~");
    let reopened = terminal.expect_capture(" \u{25b8} 2: echo FIRST-^ENTRY");
    assert!(
        !reopened.contains("\x1b[4A\r\x1b[J"),
        "opening F7 at a later prompt must not clear preceding output"
    );
    terminal.type_keys("\r");
    terminal.expect("FIRST-ENTRY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_right_uses_the_selected_template_position_after_edits() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-right-template-rule");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo 1\r");
    terminal.expect("1");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[C");
    terminal.expect("PROMPT> e");
    terminal.type_keys("x");
    terminal.expect("ex");
    terminal.type_keys("\x1b[C");
    terminal.expect("exh");
    terminal.type_keys("\x7f\x7f");
    terminal.expect("e");
    terminal.type_keys("h");
    terminal.type_keys("\x1b[C\x1b[C");
    terminal.expect("ehho");
    terminal.type_keys("\r");
    terminal.expect("ehho");
    terminal.expect("PROMPT> ");
    terminal.type_keys("dir\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x7f\x7f\x7f");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[C\x1b[C\x1b[C");
    terminal.expect("dir");
    terminal.type_keys("\x1b[C");
    terminal.expect("dir");
    terminal.type_keys("\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_f2_copies_the_template_up_to_a_character() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-f2-history");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo TEMPLATE-^VALUE\r");
    terminal.expect("TEMPLATE-VALUE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[12~");
    terminal.expect("Enter char to copy up to:");
    terminal.type_keys("-");
    terminal.expect("echo TEMPLATE");
    terminal.type_keys("-EDIT\r");
    terminal.expect("TEMPLATE-EDIT");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_completes_quoted_file_names_with_blanks() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-quoted-completion");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("completed file.txt"), b"QUOTED-CONTENT\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("type \"comp\t\r");
    terminal.expect("QUOTED-CONTENT");
    terminal.expect("PROMPT> ");
    terminal.type_keys("type comp\t\r");
    terminal.expect("QUOTED-CONTENT");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_completion_starts_with_first_alphabetical_prefix_match() {
    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-common-completion");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("alpha-one.txt"), b"COMMON-COMPLETION\n").unwrap();
    fs::write(directory.join("alpha-two.txt"), b"OTHER\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("type alp\t\r");
    terminal.expect("COMMON-COMPLETION");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_completion_treats_directory_symlinks_as_directories() {
    use std::os::unix::fs::symlink;

    let directory =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-link-completion");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("target")).unwrap();
    fs::write(directory.join("target/inside.txt"), b"LINK-DIRECTORY\n").unwrap();
    symlink("target", directory.join("linked")).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("type lin\t\\inside.txt\r");
    terminal.expect("LINK-DIRECTORY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_f1_f3_f5_f8_and_f9_edit_from_history() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-template-fkeys");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo TEMPLATE-ONE\r");
    terminal.expect("TEMPLATE-ONE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo TEMPLATE-TWO\r");
    terminal.expect("TEMPLATE-TWO");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[15~\r");
    terminal.expect("TEMPLATE-TWO");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo T\x1b[19~\r");
    terminal.expect("TEMPLATE-TWO");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[20~0\r");
    terminal.expect("Enter history number:");
    terminal.expect("echo TEMPLATE-ONE");
    terminal.type_keys("\r");
    terminal.expect("TEMPLATE-ONE");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1bOP\x1bOR\r");
    terminal.expect("TEMPLATE-ONE");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_alt_f7_clears_history_and_alt_f10_clears_macros() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-alt-fkeys");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(&home).env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey zzmacro=echo CLEARED-^MACRO\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo CLEARED-^HISTORY\r");
    terminal.expect("CLEARED-HISTORY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[21;3~\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("zzmacro\r");
    terminal.expect("'zzmacro' is not recognized");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[20;3~\r");
    terminal.expect("History cleared.");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /history > empty.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
    assert!(!fs::read_to_string(home.join("empty.txt"))
        .unwrap_or_default()
        .contains("CLEARED-HISTORY"));
}

#[test]
fn dir_p_pauses_on_a_terminal_and_continues_after_enter() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("dir-paging");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    for index in 0..8 {
        fs::write(directory.join(format!("file-{index}")), b"x").unwrap();
    }
    let mut terminal = Terminal::open();
    terminal.set_size(3, 80);
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("dir /b /p\r");
    terminal.expect("Press any key to continue . . .");
    terminal.type_keys("\r");
    terminal.expect("Press any key to continue . . .");
    terminal.type_keys("\r");
    terminal.expect("Press any key to continue . . .");
    terminal.type_keys("\r");
    terminal.expect("file-7");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_history_does_not_cross_into_a_new_window() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-persistent-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();

    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo PERSISTED-^HISTORY\r");
    terminal.expect("PERSISTED-HISTORY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));

    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[Aecho WINDOW-^LOCAL\r");
    terminal.expect("WINDOW-LOCAL");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_page_keys_recall_first_and_latest_history() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-key-history-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo OLDEST-^COMMAND\r");
    terminal.expect("OLDEST-COMMAND");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo NEWEST-^COMMAND\r");
    terminal.expect("NEWEST-COMMAND");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[5~\x1b[6~\r");
    terminal.expect("NEWEST-COMMAND");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_cursor_keys_edit_the_recalled_command_before_execution() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("cursor-edit-history-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo abc\r");
    terminal.expect("abc");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x1b[DX\r");
    terminal.expect("abX");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x1b[F ^& echo EDITED-END\r");
    terminal.expect("EDITED-END");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_right_moves_without_editing_then_restores_recalled_template() {
    let home =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-right-recalled-template");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("dir\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\x1b[A\x1b[D\x1b[C");
    terminal.expect("echo");
    terminal.type_keys("\x7f\x7f\x7f\x7f");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[C");
    terminal.expect("e");
    terminal.type_keys("\x1b[C");
    terminal.expect("ec");
    terminal.type_keys("\x7f\x7f");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn prompt_history_is_in_memory_even_with_an_unusable_home() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("prompt-home-file");
    let _ = fs::remove_file(&home);
    fs::write(&home, b"not a directory").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo MEMORY-^HISTORY\r");
    terminal.expect("MEMORY-HISTORY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("\x1b[A\r");
    terminal.expect("MEMORY-HISTORY");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn doskey_history_displays_the_session_commands_in_order() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-command-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo FIRST\r");
    terminal.expect("FIRST");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo SECOND\r");
    terminal.expect("SECOND");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /history\r");
    terminal.expect("echo FIRST\r\n");
    terminal.expect("echo SECOND\r\n");
    terminal.expect("doskey /history");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn doskey_reinstall_clears_the_current_window_history() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-reinstall-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo LEGACY_MARKER\r");
    terminal.expect("LEGACY_MARKER");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /reinstall\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /history > history.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("sh -c \"grep -q '^echo LEGACY_MARKER$' history.txt || echo CLEARED\"\r");
    terminal.expect("CLEARED\r\n");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));

    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /history > history2.txt\r");
    terminal.expect("PROMPT> ");
    terminal
        .type_keys("sh -c \"grep -q '^echo LEGACY_MARKER$' history2.txt || echo STILL-EMPTY\"\r");
    terminal.expect("STILL-EMPTY\r\n");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn doskey_listsize_limits_only_the_current_window() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-listsize");
    let home = root.join("home");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(&root).env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    for command in [
        "doskey /listsize=2",
        "echo HISTORY-ONE",
        "echo HISTORY-TWO",
        "echo HISTORY-THREE",
    ] {
        terminal.type_keys(&format!("{command}\r"));
        terminal.expect("PROMPT> ");
    }
    terminal.type_keys("doskey /history > first.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
    let first = fs::read_to_string(root.join("first.txt")).unwrap();
    assert_eq!(
        first.lines().collect::<Vec<_>>(),
        ["echo HISTORY-THREE", "doskey /history > first.txt"]
    );

    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(&root).env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /history > second.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
    let second = fs::read_to_string(root.join("second.txt")).unwrap();
    assert!(!second.contains("HISTORY-"));
}

#[test]
fn doskey_macros_define_expand_list_and_reload() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-macros");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(&directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey demo=echo first-$1$techo all-$*\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("demo one two\r");
    terminal.expect("first-one\r\n");
    terminal.expect("all-one two");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /macros > macros.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey demo=\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /macrofile=macros.txt\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("demo again\r");
    terminal.expect("first-again\r\n");
    terminal.expect("all-again");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn doskey_executable_macros_and_edit_modes_are_separate() {
    let output = run_piped(
        bat(&[]),
        b"doskey /exename=ftp.exe open=connect $*\n\
doskey /macros\n\
doskey /macros:ftp.exe\n\
doskey /insert\n\
doskey /overstrike\nexit\n"
            .to_vec(),
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "open=connect $*\n");
    let all = run_piped(
        bat(&[]),
        b"doskey bat-main=echo bat\n\
doskey /exename=ftp.exe open=connect $*\n\
doskey /macros:all\n"
            .to_vec(),
    );
    assert!(String::from_utf8_lossy(&all.stdout).contains("bat-main=echo bat"));
    assert!(String::from_utf8_lossy(&all.stdout).contains("open=connect $*"));
    assert_eq!(all.stderr, "");
    assert_eq!(output.stderr, "");
}

#[test]
fn doskey_macros_require_column_zero_and_do_not_expand_in_batch_files() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-macro-scope");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("batch.bat"), b"m value\r\n").unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.current_dir(directory);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey m=echo expanded-$1\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys(" m value\r");
    terminal.expect("'m' is not recognized");
    terminal.expect("PROMPT> ");
    terminal.type_keys("batch.bat\r");
    terminal.expect("'m' is not recognized");
    terminal.expect("PROMPT> ");
    terminal.type_keys("m value\r");
    terminal.expect("expanded-value");
    terminal.type_keys("exit 0\r");
    assert_eq!(process.exit_code(), Some(0));
}

#[test]
fn doskey_insert_and_overstrike_change_cursor_editing() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doskey-overstrike-home");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    let mut terminal = Terminal::open();
    let mut command = prompting_bat();
    command.env("HOME", &home);
    let mut process = terminal.start(command);
    terminal.expect("PROMPT> ");
    terminal.type_keys("doskey /overstrike\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("echo abc\x1b[DZ\r");
    terminal.expect("abZ");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 0\r");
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
    assert!(
        !terminal.unread().contains("PROMPT"),
        "a prompt was shown while echo was off"
    );
    terminal.type_keys("echo on\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit 2\r");
    assert_eq!(process.exit_code(), Some(2));
}

#[test]
fn interactive_bash_restores_terminal() {
    struct TestHome(std::path::PathBuf);
    impl Drop for TestHome {
        fn drop(&mut self) {
            if let Err(error) = fs::remove_dir_all(&self.0) {
                eprintln!("failed to remove {}: {error}", self.0.display());
                if !std::thread::panicking() {
                    panic!("test home cleanup failed");
                }
            }
        }
    }

    let home_path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("interactive-bash-home-{}", std::process::id()));
    fs::create_dir(&home_path).expect("create isolated bash test home");
    let home = TestHome(home_path);
    let mut terminal = Terminal::open();
    let before = terminal.settings();
    let mut command = prompting_bat();
    command
        .env("HOME", &home.0)
        .env("PS1", "BASH-PTY> ")
        .env("HISTFILE", "/dev/null")
        .env("TERM", "dumb")
        .env_remove("BASH_ENV");
    let mut process = terminal.start(command);

    terminal.expect("PROMPT> ");
    terminal.type_keys("bash --noprofile --norc -i\r");
    terminal.expect("BASH-PTY> ");
    terminal.type_keys("printf 'BASH-%s\\n' OK\r");
    terminal.expect("BASH-OK");
    terminal.type_keys("exit\r");
    terminal.expect("PROMPT> ");
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
    assert_eq!(terminal.settings(), before);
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

    let mut process = terminal.start(bat(&["/bin/sh", "-c", "stty raw -echo; kill -KILL $$"]));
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
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(0));
    assert_eq!(terminal.settings(), before);
}

#[test]
fn requested_signal_status_survives_a_child_handler() {
    const SCRIPT: &str = r#"trap 'exit 0' HUP TERM; printf 'READY\n'; while :; do :; done"#;
    const COMMAND: &str =
        r#"sh -c "trap 'exit 0' HUP TERM; printf 'READY\n'; while :; do :; done""#;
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
    assert_eq!(
        during_wait, before,
        "pipeline must restore the terminal before the next command"
    );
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
    terminal.type_keys("exit\r");
    assert_eq!(process.exit_code(), Some(128 + libc::SIGKILL));
    assert_eq!(terminal.settings(), before);
}
