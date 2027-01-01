//! The structure of a command line, as modern `cmd.exe` reads it.

use bat::command_line::{
    parse, ForItems, ForTokens, IfCondition, Node, ParseError, Redirection, RedirectionKind, Target,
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
            format!(
                "[{}]{}",
                text(&command.text),
                redirections(&command.redirections)
            )
        }
        Node::For {
            variable,
            items,
            body,
        } => {
            let items = match items {
                ForItems::Literal(items) => items
                    .iter()
                    .map(|item| format!("[{}]", text(item)))
                    .collect::<Vec<_>>()
                    .join(" "),
                ForItems::Range { start, step, end } => format!("/l [{start},{step},{end}]"),
                ForItems::Directories(pattern) => format!("/d [{}]", text(pattern)),
                ForItems::Recursive { root, pattern } => {
                    format!("/r [{}] [{}]", text(root), text(pattern))
                }
                ForItems::File {
                    path,
                    tokens,
                    delimiters,
                    skip,
                    eol,
                } => {
                    let tokens = match tokens {
                        ForTokens::All => "*".to_owned(),
                        ForTokens::Indices(tokens) => tokens
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    };
                    let skip = if *skip == 0 {
                        String::new()
                    } else {
                        format!(" skip={skip}")
                    };
                    let eol = if *eol == b';' {
                        String::new()
                    } else {
                        format!(" eol={}", char::from(*eol))
                    };
                    format!(
                        "{} [{}] [{}] [{}]{skip}{eol}",
                        "/f",
                        tokens,
                        text(delimiters).replace(' ', "_"),
                        text(path)
                    )
                }
                ForItems::Command {
                    command,
                    tokens,
                    delimiters,
                    skip,
                    eol,
                } => {
                    let tokens = match tokens {
                        ForTokens::All => "*".to_owned(),
                        ForTokens::Indices(tokens) => tokens
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    };
                    let skip = if *skip == 0 {
                        String::new()
                    } else {
                        format!(" skip={skip}")
                    };
                    let eol = if *eol == b';' {
                        String::new()
                    } else {
                        format!(" eol={}", char::from(*eol))
                    };
                    format!(
                        "{} [{}] [{}] ['{}']{skip}{eol}",
                        "/f",
                        tokens,
                        text(delimiters).replace(' ', "_"),
                        text(command)
                    )
                }
                ForItems::String {
                    text: source,
                    tokens,
                    delimiters,
                    skip,
                    eol,
                } => {
                    let tokens = match tokens {
                        ForTokens::All => "*".to_owned(),
                        ForTokens::Indices(tokens) => tokens
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    };
                    let skip = if *skip == 0 {
                        String::new()
                    } else {
                        format!(" skip={skip}")
                    };
                    let eol = if *eol == b';' {
                        String::new()
                    } else {
                        format!(" eol={}", char::from(*eol))
                    };
                    format!(
                        "{} [{}] [{}] [\"{}\"]{skip}{eol}",
                        "/f",
                        tokens,
                        text(delimiters).replace(' ', "_"),
                        text(source)
                    )
                }
            };
            format!("(for {} {} {})", char::from(*variable), items, shape(body))
        }
        Node::Help(command) => format!("(help {})", text(command)),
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
                IfCondition::Defined(name) => format!("[defined {}]", text(name)),
                IfCondition::CmdExtVersion(version) => {
                    format!("[cmdextversion {version}]")
                }
                IfCondition::Compare {
                    left,
                    right,
                    operator,
                } => {
                    let operator = match operator {
                        bat::command_line::Comparison::Equal => "equ",
                        bat::command_line::Comparison::NotEqual => "neq",
                        bat::command_line::Comparison::Less => "lss",
                        bat::command_line::Comparison::LessOrEqual => "leq",
                        bat::command_line::Comparison::Greater => "gtr",
                        bat::command_line::Comparison::GreaterOrEqual => "geq",
                    };
                    format!("[{} {operator} {}]", text(left), text(right))
                }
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
        Node::Group {
            body,
            redirections: list,
        } => {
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
        assert_eq!(
            parsed.as_ref().map(shape).unwrap_or_default(),
            *expected,
            "{line:?}"
        );
    }
}

fn check_error(expected: ParseError, lines: &[&str]) {
    for line in lines {
        assert_eq!(
            parse(line.as_bytes()).err().as_ref(),
            Some(&expected),
            "{line:?}"
        );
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
    check(&[
        ("", ""),
        ("  \t ", ""),
        (" ;,= dir /b", "[dir /b]"),
        ("a&;b", "(& [a] [b])"),
    ]);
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
        (
            "if defined PATH (echo yes)",
            "(if [defined PATH] (group [echo yes]) )",
        ),
        (
            "if 2 lss 10 (echo yes)",
            "(if [2 lss 10] (group [echo yes]) )",
        ),
        (
            "if 0x10 equ 16 (echo yes)",
            "(if [0x10 equ 16] (group [echo yes]) )",
        ),
        (
            "if 2 neq 3 (echo yes)",
            "(if [2 neq 3] (group [echo yes]) )",
        ),
        (
            "if 2 leq 10 (echo yes)",
            "(if [2 leq 10] (group [echo yes]) )",
        ),
        (
            "if 10 gtr 2 (echo yes)",
            "(if [10 gtr 2] (group [echo yes]) )",
        ),
        (
            "if 10 geq 10 (echo yes)",
            "(if [10 geq 10] (group [echo yes]) )",
        ),
        (
            "if cmdextversion 2 (echo yes)",
            "(if [cmdextversion 2] (group [echo yes]) )",
        ),
    ]);
}

#[test]
fn if_accepts_an_unparenthesised_body_that_owns_the_rest_of_the_line() {
    check(&[
        (
            "if 1==1 echo yes & echo after",
            "(if [1 == 1] (& [echo yes ] [echo after]) )",
        ),
        (
            "if exist \"some file\" echo found",
            "(if [exist \"some file\"] [echo found] )",
        ),
    ]);
}

#[test]
fn simple_for_has_a_variable_set_and_body() {
    check(&[(
        "for %i in (a,b;c d) do echo %i",
        "(for i [a] [b] [c] [d] [echo %i])",
    )]);
}

#[test]
fn for_body_can_be_a_sequence() {
    check(&[(
        "for %i in (a b) do echo %i& echo z",
        "(for i [a] [b] (& [echo %i] [echo z]))",
    )]);
}

#[test]
fn for_help_is_a_help_node() {
    check(&[("for /?", "(help FOR)")]);
}

#[test]
fn if_help_is_a_help_node() {
    check(&[("if /?", "(help IF)")]);
}

#[test]
fn for_l_has_a_numeric_sequence() {
    check(&[(
        "for /l %i in (1,2,5) do echo %i",
        "(for i /l [1,2,5] [echo %i])",
    )]);
}

#[test]
fn for_l_rejects_a_zero_step() {
    check_error(
        ParseError::MissingCommand,
        &["for /l %i in (1,0,3) do echo %i"],
    );
}

#[test]
fn for_d_has_a_directory_pattern() {
    check(&[(
        "for /d %i in (d\\*) do echo %i",
        "(for i /d [d\\*] [echo %i])",
    )]);
}

#[test]
fn for_r_has_a_root_and_file_pattern() {
    check(&[(
        "for /r d %i in (*.txt) do echo %i",
        "(for i /r [d] [*.txt] [echo %i])",
    )]);
}

#[test]
fn for_f_has_options_and_a_file() {
    check(&[(
        "for /f \"tokens=1,2 delims=,\" %i in (lines.txt) do echo %i %j",
        "(for i /f [1,2] [,] [lines.txt] [echo %i %j])",
    )]);
}

#[test]
fn for_f_has_a_command_source() {
    check(&[(
        "for /f \"tokens=1,2\" %i in ('echo hello world') do echo %i %j",
        "(for i /f [1,2] [_\t] ['echo hello world'] [echo %i %j])",
    )]);
}

#[test]
fn for_f_has_a_skip_count() {
    check(&[(
        "for /f \"skip=2 tokens=1\" %i in (lines.txt) do echo %i",
        "(for i /f [1] [_\t] [lines.txt] skip=2 [echo %i])",
    )]);
}

#[test]
fn for_f_has_an_eol_character() {
    check(&[(
        "for /f \"eol=b tokens=*\" %i in (lines.txt) do echo %i",
        "(for i /f [*] [_\t] [lines.txt] eol=b [echo %i])",
    )]);
}

#[test]
fn for_f_accepts_usebackq() {
    check(&[(
        "for /f \"usebackq tokens=*\" %i in (\"name with space.txt\") do echo %i",
        "(for i /f [*] [_\t] [\"name with space.txt\"] [echo %i])",
    )]);
}

#[test]
fn for_f_expands_token_ranges() {
    check(&[(
        "for /f \"tokens=1-3,5\" %i in (lines.txt) do echo %i",
        "(for i /f [1,2,3,5] [_\t] [lines.txt] [echo %i])",
    )]);
    check_error(
        ParseError::MissingCommand,
        &["for /f \"tokens=3-1\" %i in (lines.txt) do echo %i"],
    );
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
    check_error(
        ParseError::MissingTarget,
        &["a >", "a > & b", "a 2>&x", "(a) <"],
    );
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
    let Node::Command(first) = &commands[0] else {
        panic!("not a command")
    };
    let Node::Command(second) = &commands[1] else {
        panic!("not a command")
    };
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
