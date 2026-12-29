//! Recorded cmd.exe behavior. The batch files and expected output in
//! tests/reference also run on Windows; this checks bat against the same files.

mod common;

use bat::expansion::{expand, Arguments, Source};
use bat::variables::Variables;
use common::{bat, run_piped};
use std::fs;
use std::path::Path;

fn expanded(line: &str, variables: &Variables, source: Source) -> String {
    let expanded = expand(line.as_bytes(), variables, source).expect(line);
    String::from_utf8(expanded).expect(line)
}

/// The parameters of `call :args a "b c",d` in expansion.bat.
fn called_arguments() -> Arguments {
    Arguments {
        values: [":args", "a", "\"b c\"", "d"].map(|value| value.as_bytes().to_vec()).to_vec(),
        all: b"a \"b c\",d".to_vec(),
    }
}

/// bat cannot run batch files yet, but its prompt runs these lines the same way.
/// The case runs in an empty directory of its own.
fn check_at_prompt(name: &str, script: &[u8], recorded: &str) {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // A previous run may have left it behind, or not.
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("create scratch directory");
    let mut command = bat(&[]);
    command.current_dir(&directory);

    let output = run_piped(command, script.to_vec());

    let printed = String::from_utf8_lossy(&output.stdout);
    let printed: Vec<&str> = printed.lines().collect();
    let expected: Vec<&str> = recorded.lines().collect();
    assert_eq!(printed, expected, "{}", output.stderr);
}

#[test]
fn redirections_and_pipes_match_the_recorded_cmd_output() {
    let script = include_bytes!("reference/streams.bat");
    check_at_prompt("streams", script, include_str!("reference/streams.out"));
}

#[test]
fn directory_names_match_the_recorded_cmd_output() {
    let script = include_bytes!("reference/directories.bat");
    check_at_prompt("directories", script, include_str!("reference/directories.out"));
}

#[test]
fn program_lookup_matches_the_recorded_cmd_output() {
    let script = include_bytes!("reference/programs.bat");
    check_at_prompt("programs", script, include_str!("reference/programs.out"));
}

/// bat cannot run batch files yet, so this expands the lines that print a case.
#[test]
fn expansion_matches_the_recorded_cmd_output() {
    let script = include_str!("reference/expansion.bat");
    let mut variables = Variables::default();
    variables.set(b"v", b"abcdef");
    let arguments = called_arguments();
    let batch = Source::BatchFile(&arguments);

    let mut printed = Vec::new();
    for line in script.lines() {
        if line.starts_with("echo ") {
            printed.push(expanded(line, &variables, batch));
        } else if line.starts_with("cmd /c ") {
            let outer = expanded(line, &variables, batch);
            let inner = outer.trim_start_matches("cmd /c ").trim_matches('"');
            printed.push(expanded(inner, &variables, Source::CommandLine));
        }
    }
    let printed: Vec<&str> = printed.iter().map(|line| &line["echo ".len()..]).collect();

    let expected: Vec<&str> = include_str!("reference/expansion.out").lines().collect();
    assert_eq!(printed, expected);
}
