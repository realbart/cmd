//! Percent expansion, the phase that precedes parsing.

use bat::expansion::{expand, expand_delayed, Arguments, Source, UnsupportedModifier};
use bat::variables::Variables;

fn variables() -> Variables {
    let mut variables = Variables::default();
    for (name, value) in [("v", "abcdef"), ("Word", "héllo"), ("self", "%v%"), ("a b", "spaced")] {
        variables.set(name.as_bytes(), value.as_bytes());
    }
    variables
}

fn arguments() -> Arguments {
    Arguments {
        values: ["run.bat", "a", "\"b c\""].iter().map(|value| value.as_bytes().to_vec()).collect(),
        all: b"a \"b c\",d".to_vec(),
    }
}

fn check(source: Source, cases: &[(&str, &str)]) {
    let variables = variables();
    for (line, expected) in cases {
        let expanded = expand(line.as_bytes(), &variables, source).expect(line);
        assert_eq!(String::from_utf8_lossy(&expanded), *expected, "{line:?}");
    }
}

fn in_batch(cases: &[(&str, &str)]) {
    check(Source::BatchFile(&arguments()), cases);
}

#[test]
fn variables_are_replaced_once_and_names_ignore_case() {
    in_batch(&[
        ("echo %v% %V%", "echo abcdef abcdef"),
        ("%WORD%%a b%", "héllospaced"),
        ("%self%", "%v%"),
    ]);
}

#[test]
fn a_command_line_keeps_what_it_cannot_expand() {
    check(
        Source::CommandLine,
        &[
            ("%nope% 50% %% %1 %*", "%nope% 50% %% %1 %*"),
            ("%nope%v%", "%nopeabcdef"),
            ("%%v%%", "%abcdef%"),
            ("%nope:a=b%", "%nope:a=b%"),
        ],
    );
}

#[test]
fn a_batch_file_drops_what_it_cannot_expand() {
    in_batch(&[
        ("[%nope%] [%%] [%%v%%]", "[] [%] [%v%]"),
        ("[50%]", "[50]"),
        // Two lone percent signs enclose an unknown name.
        ("[50%] [%%] [%%v%%]", "[50abcdef]"),
        ("[%nope:a=b%]", "[a=b]"),
        ("%v", "v"),
    ]);
}

#[test]
fn substrings_count_characters_from_either_end() {
    in_batch(&[
        ("%v:~1,2% %v:~-2% %v:~0,-2% %v:~,3%", "bc ef abcd abc"),
        ("[%v:~9%] [%v:~2,-9%] [%v:~-9,2%]", "[] [] [ab]"),
        ("%word:~1,2%", "él"),
        // cmd.exe reads a number it cannot parse as zero.
        ("%v:~x%", "abcdef"),
    ]);
}

#[test]
fn replacements_ignore_case() {
    in_batch(&[
        ("%V:CD=x% %v:b=% %v:*cd=x% %v:zz=x%", "abxef acdef xef abcdef"),
        ("%word:É=e%", "hello"),
    ]);
}

#[test]
fn parameters_are_replaced_in_batch_files() {
    in_batch(&[
        ("[%0][%1][%2][%9]", "[run.bat][a][\"b c\"][]"),
        ("[%~2][%~1]", "[b c][a]"),
        ("[%*]", "[a \"b c\",d]"),
    ]);
}

#[test]
fn path_modifiers_are_refused_until_they_are_supported() {
    let arguments = arguments();
    let result = expand(b"%~dp0", &variables(), Source::BatchFile(&arguments));
    assert_eq!(result, Err(UnsupportedModifier));
}

#[test]
fn setting_an_empty_value_removes_a_variable() {
    let mut variables = variables();
    variables.set(b"V", b"");
    assert_eq!(variables.get(b"v"), None);
}

fn delayed(cases: &[(&str, &str)]) {
    let variables = variables();
    for (text, expected) in cases {
        let expanded = expand_delayed(text.as_bytes(), &variables);
        assert_eq!(String::from_utf8_lossy(&expanded), *expected, "{text:?}");
    }
}

#[test]
fn delayed_expansion_replaces_names_ignoring_case() {
    delayed(&[
        ("[!v!] [!V!] [!word!]", "[abcdef] [abcdef] [héllo]"),
        ("!v!!v!", "abcdefabcdef"),
        ("[!v!x!v!]", "[abcdefxabcdef]"),
        ("!a b!", "spaced"),
        // The inserted value is not expanded again.
        ("[!self!]", "[%v%]"),
    ]);
}

#[test]
fn delayed_expansion_drops_what_it_cannot_expand() {
    delayed(&[
        ("[!nope!] [!!]", "[] []"),
        ("[50!]", "[50]"),
        ("[!v]", "[v]"),
        ("[%v%]", "[%v%]"),
    ]);
}

#[test]
fn delayed_expansion_takes_substrings_and_replacements() {
    delayed(&[
        ("[!v:c=X!] [!v:~1,2!] [!v:~-2!] [!V:CD=x!]", "[abXdef] [bc] [ef] [abxef]"),
        ("[!nope:a=b!]", "[]"),
    ]);
}
