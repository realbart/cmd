//! The command language of `bat` itself, as read from redirected input.

mod common;

use common::{bat, run_piped, Output, Running};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::Stdio;

fn session(lines: &str) -> Output {
    let mut command = bat(&[]);
    command.env_remove("PROMPT");
    run_piped(command, lines.as_bytes().to_vec())
}

fn check_output(lines: &str, expected: &str) {
    let output = session(lines);
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{lines:?}: {}", output.stderr);
}

#[test]
fn echo_prints_its_text_as_typed() {
    check_output(
        "echo hello  world \necho.\necho.on\n@echo,x\nECHO\nrem echo no\n\necho off\necho\n",
        "hello  world \n\non\nx\nECHO is on.\nECHO is off.\n",
    );
}

#[test]
fn set_defines_variables_that_programs_inherit() {
    check_output(
        "set Greeting=hi there\necho [%greeting%]\nsh -c \"echo $Greeting\"\n\
         set \"q=a&b\"\nset q\nset GREETING=\necho [%greeting%]\n",
        "[hi there]\nhi there\nq=a&b\n[%greeting%]\n",
    );
    let output = session("set nope_at_all\n");
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("Environment variable nope_at_all not defined"));
}

#[test]
fn the_dos_directory_is_in_front_of_path() {
    let output = session("set PATH\n");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.lines().next().unwrap().contains("/dos:"), "{text}");
}

#[test]
fn operators_and_groups_follow_the_exit_status() {
    check_output(
        "false && echo no || echo yes\ntrue || echo no\n(echo a& echo b) && echo c\n",
        "yes\na\nb\nc\n",
    );
}

#[test]
fn unfinished_lines_continue_on_the_next_one() {
    check_output("echo a ^\nb\n(\necho c\n)\n", "a b\nc\n");
}

#[test]
fn cd_changes_the_directory_of_the_session() {
    check_output("cd /tmp\ncd\npwd\ncd..\ncd\n", "/tmp\n/tmp\n/\n");
    let output = session("cd /no/such/place\nexit\n");
    assert_eq!(output.status, 1);
    assert!(output.stderr.contains("cannot find the path"), "{}", output.stderr);
}

#[test]
fn programs_get_their_arguments_without_quotes() {
    check_output("printf [%s] \"a b\" c=d \"e\\\"f\" \"\"\n", "[a b][c=d][e\"f][]");
}

#[test]
fn exit_ends_the_session_with_a_status() {
    assert_eq!(session("exit 3\necho no\n").status, 3);
    assert_eq!(session("exit /b 4\n").status, 4);
    assert_eq!(session("sh -c \"exit 5\"\nexit\n").status, 5);
    assert_eq!(session("sh -c \"exit 6\"\n").status, 6);
}

#[test]
fn unknown_programs_and_unsupported_syntax_are_reported() {
    let output = session("no-such-program x\necho a | cat\necho b > file\necho & & b\necho after\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "after\n");
    for message in [
        "'no-such-program' is not recognized",
        "Pipes and redirections are not supported yet",
        "& was unexpected",
    ] {
        assert!(output.stderr.contains(message), "{}", output.stderr);
    }
}

#[test]
fn programs_read_the_input_that_follows_their_line() {
    check_output("cat\nnot a command\n", "not a command\n");
}

#[test]
fn ending_bat_ends_the_session_with_its_command() {
    let mut command = bat(&[]);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut input = process.0.stdin.take().unwrap();
    input.write_all(b"sh -c \"echo ready; exec sleep 30\"\necho no\n").unwrap();
    let mut output = BufReader::new(process.0.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    process.signal(libc::SIGTERM);
    assert_eq!(process.exit_code(), Some(143));
    line.clear();
    output.read_to_string(&mut line).unwrap();
    assert_eq!(line, "");
}
