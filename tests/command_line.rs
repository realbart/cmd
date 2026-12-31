//! The structure of a command line, as modern `cmd.exe` reads it.

use bat::command_line::{
    parse, IfCondition, Node, ParseError, Redirection, RedirectionKind, Target,
};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn redirections(list: &[Redirection]) -> String {
    list.iter()
        .map(|redirection| {
            let operator = match redirection.kind {
                RedirectionKind::Input => "<",
                RedirectionKind::Output => ">",
                RedirectionKind::Append => ">>",
            };
            let target = match &redirection.target {
                Target::File(name) => text(name),
                Target::Handle(handle) => format!("&{handle}"),
            };
            format!("{{{}{operator}{target}}}", redirection.handle)
        })
        .collect()
}

/// A compact notation of the tree: `[command]{redirection}` and `(operator parts)`.
fn shape(node: &Node) -> String {
    let joined = |operator: &str, parts: &[Node]| {
        let parts: Vec<String> = parts.iter().map(shape).collect();
        format!("({operator} {})", parts.join(" "))
    };
    match node {
        Node::Command(command) => {
            format!("[{}]{}", text(&command.text), redirections(&command.redirections))
        }
        Node::If {
            condition,
            negate,
            when_true,
            when_false,
        } => {
            let false_branch = when_false.as_deref().map(shape).unwrap_or_default();
            let condition = match condition {
                IfCondition::Equal {
                    left,
                    right,
                    ignore_case,
                } => format!(
                    "{}[{} == {}]",
                    if *ignore_case { "/i " } else { "" },
                    text(left),
                    text(right)
                ),
                IfCondition::ErrorLevel(level) => format!("[errorlevel {level}]"),
                IfCondition::Exists(path) => format!("[exist {}]", text(path)),
            };
            let negation = if *negate { "not " } else { "" };
            format!(
                "(if {}{} {} {})",
                negation,
                condition,
                shape(when_true),
                false_branch
            )
        }
        Node::Group { body, redirections: list } => {
            format!("(group {}){}", shape(body), redirections(list))
        }
        Node::Pipe(parts) => joined("|", parts),
        Node::And(parts) => joined("&&", parts),
        Node::Or(parts) => joined("||", parts),
        Node::Sequence(parts) => joined("&", parts),
    }
}

fn check(cases: &[(&str, &str)]) {
    for (line, expected) in cases {
        let parsed = parse(line.as_bytes()).unwrap_or_else(|error| panic!("{line:?}: {error}"));
        assert_eq!(parsed.as_ref().map(shape).unwrap_or_default(), *expected, "{line:?}");
    }
}

fn check_error(expected: ParseError, lines: &[&str]) {
    for line in lines {
        assert_eq!(parse(line.as_bytes()).err().as_ref(), Some(&expected), "{line:?}");
    }
}

#[test]
fn operators_bind_from_pipe_to_ampersand() {
    check(&[
        ("echo a", "[echo a]"),
        ("a & b", "(& [a ] [b])"),
        ("a && b || c & d", "(& (|| (&& [a ] [b ]) [c ]) [d])"),
        ("a || b | c && d", "(|| [a ] (&& (| [b ] [c ]) [d]))"),
        ("a &", "[a ]"),
    ]);
}

#[test]
fn leading_delimiters_and_empty_lines_are_skipped() {
    check(&[("", ""), ("  \t ", ""), (" ;,= dir /b", "[dir /b]"), ("a&;b", "(& [a] [b])")]);
}

#[test]
fn quotes_and_carets_make_operators_ordinary_text() {
    check(&[
        (r#"echo "a & b | c > d" e"#, r#"[echo "a & b | c > d" e]"#),
        (r#"echo "open & quote"#, r#"[echo "open & quote]"#),
        ("echo a^&b ^| ^> ^^", "[echo a&b | > ^]"),
        (r#"echo "a^b""#, r#"[echo "a^b"]"#),
        // The escaped quote does not open quoting, so the `&` separates two commands.
        (r#"echo ^"a & b""#, r#"(& [echo "a ] [b"])"#),
    ]);
}

#[test]
fn a_caret_at_the_end_of_a_line_continues_it() {
    check(&[
        ("echo a ^\nb", "[echo a b]"),
        ("echo a ^\r\n& b", "[echo a & b]"),
        ("echo a |^\r\nfind", "(| [echo a ] [find])"),
    ]);
    check_error(ParseError::Incomplete, &["echo a ^", "echo a ^\n"]);
}

#[test]
fn redirections_may_stand_anywhere_in_a_command() {
    check(&[
        ("echo a>x", "[echo a]{1>x}"),
        ("echo a >> x", "[echo a ]{1>>x}"),
        ("sort < in > out", "[sort  ]{0<in}{1>out}"),
        (">c echo a b", "[echo a b]{1>c}"),
        ("echo>c a", "[echo a]{1>c}"),
        (r#"type x > "a b.txt""#, r#"[type x ]{1>"a b.txt"}"#),
        ("dir > x^&y", "[dir ]{1>x&y}"),
        ("> empty", "[]{1>empty}"),
    ]);
}

#[test]
fn a_digit_is_a_handle_only_when_it_stands_alone() {
    check(&[
        ("run 2>err", "[run ]{2>err}"),
        ("run > out 2>&1", "[run  ]{1>out}{2>&1}"),
        ("run 1<&2", "[run ]{1<&2}"),
        ("2>err run", "[run]{2>err}"),
        ("echo a2>x", "[echo a2]{1>x}"),
        ("echo ^2>x", "[echo 2]{1>x}"),
    ]);
}

#[test]
fn parentheses_group_only_where_a_command_starts() {
    check(&[
        ("(a & b) && c", "(&& (group (& [a ] [b])) [c])"),
        ("(a\nb\n)", "(group (& [a] [b]))"),
        ("((a)) > log 2>&1", "(group (group [a])){1>log}{2>&1}"),
        ("echo (a)", "[echo (a)]"),
        ("(echo a^) )", "(group [echo a) ])"),
        (r#"(echo ")" )"#, r#"(group [echo ")" ])"#),
    ]);
}

#[test]
fn echo_suppression_can_prefix_a_group() {
    check(&[
        ("@(a)", "(group [a])"),
        ("@ (a)", "(group [a])"),
        ("@@(a)", "(group [a])"),
        ("@(@(a)&b)", "(group (& (group [a]) [b]))"),
        ("@(\na\nb\n)", "(group (& [a] [b]))"),
        ("@(a)&&b", "(&& (group [a]) [b])"),
        ("@(a)|b", "(| (group [a]) [b])"),
        ("@(a)>log", "(group [a]){1>log}"),
        ("@,(a)", "[@,(a)]"),
        ("@echo (a)", "[@echo (a)]"),
        ("@rem (a)", "[@rem (a)]"),
    ]);
}

#[test]
fn if_has_parenthesised_true_and_false_blocks() {
    check(&[
        (
            "if 1==1 (echo yes) else (echo no)",
            "(if [1 == 1] (group [echo yes]) (group [echo no]))",
        ),
        (
            "if /i A==a (echo yes)",
            "(if /i [A == a] (group [echo yes]) )",
        ),
        (
            "if errorlevel 3 (echo yes)",
            "(if [errorlevel 3] (group [echo yes]) )",
        ),
        (
            "if not 1==2 (echo yes)",
            "(if not [1 == 2] (group [echo yes]) )",
        ),
        (
            "if exist \"some file\" (echo yes)",
            "(if [exist \"some file\"] (group [echo yes]) )",
        ),
    ]);
}

#[test]
fn rem_keeps_the_rest_of_the_line() {
    check(&[
        ("rem a & b > c ( ^", "[rem a & b > c ( ^]"),
        ("a & REM x | y", "(& [a ] [REM x | y])"),
        ("remark a & b", "(& [remark a ] [b])"),
        ("@rem a & b", "[@rem a & b]"),
        ("rem&echo X", "[rem&echo X]"),
        ("@rem&echo X", "[@rem&echo X]"),
        ("@echo a & b", "(& [@echo a ] [b])"),
    ]);
}

#[test]
fn unfinished_lines_ask_for_more() {
    check_error(ParseError::Incomplete, &["(", "(a", "(a &\n", "(rem )"]);
    check_error(ParseError::Incomplete, &["@(", "@ (a", "@@("]);
    check_error(ParseError::Unexpected(")"), &["@()"]);
}

#[test]
fn malformed_lines_are_refused() {
    check_error(ParseError::Unexpected("&"), &["& a", "a & & b", "(&)"]);
    check_error(ParseError::Unexpected("|"), &["| a", "a ||| b"]);
    check_error(ParseError::Unexpected(")"), &[")", "()", "(a) & )"]);
    check_error(ParseError::Unexpected("("), &["(a) (b)"]);
    check_error(ParseError::Unexpected("text"), &["(a) b"]);
    check_error(ParseError::MissingCommand, &["a |", "a &&", "a || \n"]);
    check_error(ParseError::MissingTarget, &["a >", "a > & b", "a 2>&x", "(a) <"]);
}

#[test]
fn deep_nesting_is_refused_instead_of_exhausting_the_stack() {
    check_error(ParseError::TooDeeplyNested, &[&"(".repeat(100_000)]);
    let nested = format!("{}a{}", "@(".repeat(65), ")".repeat(65));
    check_error(ParseError::TooDeeplyNested, &[&nested]);
}

#[test]
fn bytes_that_are_not_utf8_are_kept() {
    let Ok(Some(Node::Command(command))) = parse(b"echo \xff\xfe") else {
        panic!("not a command");
    };
    assert_eq!(command.text, b"echo \xff\xfe");
}

#[test]
fn raw_command_syntax_keeps_escapes_across_redirections_and_pipes() {
    let input = br#"tool a^\b "c^\d" ^> 2>nul|other ^\x"#;
    let Some(Node::Pipe(commands)) = parse(input).unwrap() else {
        panic!("not a pipe");
    };
    let Node::Command(first) = &commands[0] else { panic!("not a command") };
    let Node::Command(second) = &commands[1] else { panic!("not a command") };
    assert_eq!(first.text, br#"tool a\b "c^\d" > "#);
    assert_eq!(second.text, br"other \x");
    assert_eq!(first.raw_text, br#"tool a^\b "c^\d" ^> "#);
    assert_eq!(second.raw_text, br"other ^\x");

    let Some(Node::Command(remark)) = parse(b"@rem \xff ^\\ & rest").unwrap() else {
        panic!("not a remark");
    };
    assert_eq!(remark.raw_text, b"@rem \xff ^\\ & rest");

    let Some(Node::Command(continued)) = parse(b"tool a^\nb").unwrap() else {
        panic!("not a continued command");
    };
    assert_eq!(continued.text, b"tool ab");
    assert_eq!(continued.raw_text, b"tool a^\nb");
}
