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
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        expected,
        "{lines:?}: {}",
        output.stderr
    );
}

#[test]
fn echo_prints_its_text_as_typed() {
    check_output(
        "echo hello  world \necho.\necho.on\n@echo,x\nECHO\nrem echo no\n\necho off\necho\n",
        "hello  world \n\non\nx\nECHO is on.\nECHO is off.\n",
    );
}

#[test]
fn goto_outside_a_batch_file_is_silent() {
    let output =
        session("goto nowhere & echo after\necho [%errorlevel%]\ngoto\necho [%errorlevel%]\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "after\n[0]\n[1]\n");
    assert_eq!(output.stderr, "");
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
    assert!(output
        .stderr
        .contains("Environment variable nope_at_all not defined"));
}

#[test]
fn inherited_empty_variables_are_visible_until_deleted() {
    let mut command = bat(&[]);
    command.env("EMPTY", "").env_remove("PROMPT");
    let lines = b"echo [%EMPTY%]\nif defined empty (echo defined) else (echo absent)\n\
                  set EMPTY\nprintenv EMPTY\nset EMPTY=\necho [%EMPTY%]\n\
                  if defined empty (echo defined) else (echo absent)\n";
    let output = run_piped(command, lines.to_vec());
    assert_eq!(
        output.stdout, b"[]\ndefined\nEMPTY=\n\n[%EMPTY%]\nabsent\n",
        "{}",
        output.stderr
    );
}

#[test]
fn the_dos_directory_is_in_front_of_path() {
    let output = session("set PATH\n");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let first = text.lines().next().unwrap().split(';').next().unwrap();
    assert!(
        first.starts_with("PATH=A:\\") && first.ends_with("\\dos"),
        "{text}"
    );
}

#[test]
fn the_home_variables_show_the_home_directory_on_its_drive() {
    let shown = |arguments: &[&str], home: &str| {
        let mut command = bat(arguments);
        command
            .env_remove("PROMPT")
            .env("HOME", home)
            .env("USERPROFILE", "inherited");
        let lines = b"echo %HOMEDRIVE% %HOMEPATH% %USERPROFILE%\n".to_vec();
        String::from_utf8_lossy(&run_piped(command, lines).stdout).into_owned()
    };
    assert_eq!(shown(&[], "/tmp"), "A: \\tmp A:\\tmp\n");
    assert_eq!(shown(&["-m", "h=/tmp"], "/tmp"), "H: \\ H:\\\n");
    // No drive shows it: the variables are not there.
    let elsewhere = ["-m", "a=", "-m", "w=/usr"];
    assert_eq!(
        shown(&elsewhere, "/tmp"),
        "%HOMEDRIVE% %HOMEPATH% %USERPROFILE%\n"
    );
}

#[test]
fn operators_and_groups_follow_the_exit_status() {
    check_output(
        "false && echo no || echo yes\ntrue || echo no\n(echo a& echo b) && echo c\n",
        "yes\na\nb\nc\n",
    );
}

#[test]
fn errorlevel_expands_external_status_and_survives_echo() {
    let output = session("sh -c \"exit 7\"\necho %ERRORLEVEL% %errorlevel:~0,1%\n");
    assert_eq!(output.stdout, b"7 7\n", "{}", output.stderr);
    assert_eq!(output.status, 7, "{}", output.stderr);
}

#[test]
fn command_success_controls_operators_independently_of_errorlevel() {
    let output = session(
        "sh -c \"exit 7\"\n\
         echo before&&echo and-ran||echo and-wrong\n\
         echo success||echo wrong\n\
         set BAT_ERRORLEVEL_TEST=value\n\
         echo %ERRORLEVEL%\n",
    );
    assert_eq!(
        output.stdout, b"before\nand-ran\nsuccess\n7\n",
        "{}",
        output.stderr
    );
}

#[test]
fn or_fallback_sets_errorlevel_to_one() {
    let output = session("sh -c \"exit 7\"||echo fallback\necho %ERRORLEVEL%\n");
    assert_eq!(output.stdout, b"fallback\n1\n", "{}", output.stderr);
    assert_eq!(output.status, 1, "{}", output.stderr);
}

#[test]
fn pipeline_after_failure_starts_with_zero_errorlevel() {
    let output = session("sh -c \"exit 7\"\nrem|rem\n");
    assert!(output.stdout.is_empty(), "{}", output.stderr);
    assert_eq!(output.status, 0, "{}", output.stderr);
}

#[test]
fn unfinished_lines_continue_on_the_next_one() {
    check_output("echo a ^\nb\n(\necho c\n)\n", "a b\nc\n");
}

#[test]
fn cd_changes_the_directory_of_the_session() {
    check_output("cd /tmp\ncd\npwd\ncd..\ncd\n", "A:\\tmp\n/tmp\nA:\\\n");
    let output = session("cd /no/such/place\nexit\n");
    assert_eq!(output.status, 1);
    assert!(
        output.stderr.contains("cannot find the path"),
        "{}",
        output.stderr
    );
}

#[test]
fn programs_get_their_arguments_without_quotes() {
    check_output(
        "printf [%s] \"a b\" c=d \"e\\\"f\" \"\"\n",
        "[a b][c=d][e\"f][]",
    );
}

/// As in the earlier C# implementation, an open `(` after the condition asks for
/// more lines; at a terminal that is the `More? ` prompt.
#[test]
fn an_if_block_continues_on_the_next_lines() {
    check_output(
        "if 1==1 (\necho yes\n) else (\necho no\n)\n\
         if 1==2 (\necho no\n) else (\necho yes\n)\n\
         if \"a\"==\"A\" (\necho no\n) else (\necho case\n)\n\
         if /i \"a\"==\"A\" (\necho ignore-case\n) else (\necho no\n)\n\
         if not 1==2 (\necho not-equal\n) else (\necho no\n)\n\
         sh -c \"exit 3\"\n\
         if errorlevel 3 (\necho at-least\n) else (\necho no\n)\n\
         if errorlevel 4 (\necho no\n) else (\necho below\n)\n\
         if not errorlevel 4 (\necho not-at-least\n) else (\necho no\n)\n",
        "yes\nyes\ncase\nignore-case\nnot-equal\nat-least\nbelow\nnot-at-least\n",
    );
}

#[test]
fn if_defined_checks_static_and_dynamic_variables() {
    check_output(
        "set present=value\n\
         if defined PRESENT (echo set) else (echo no)\n\
         if defined missing (echo no) else (echo absent)\n\
         if not defined missing (echo not-set) else (echo no)\n\
         if defined errorlevel (echo dynamic) else (echo no)\n",
        "set\nabsent\nnot-set\ndynamic\n",
    );
}

#[test]
fn if_lss_compares_numbers_as_numbers_and_other_values_as_strings() {
    check_output(
        "if 2 lss 10 (echo numeric) else (echo no)\n\
         if 10 lss 9 (echo no) else (echo reversed)\n\
         if \"2\" lss \"10\" (echo no) else (echo quoted)\n\
         if a lss b (echo lexical) else (echo no)\n",
        "numeric\nreversed\nquoted\nlexical\n",
    );
}

#[test]
fn if_overflowing_numbers_fall_back_to_string_comparison() {
    let output = session(
        "if 170141183460469231731687303715884105728 lss 9 echo smaller-string\n\
if 9 gtr 170141183460469231731687303715884105728 echo greater-string\n",
    );
    assert_eq!(output.stdout, b"smaller-string\ngreater-string\n");
    assert_eq!(output.stderr, "");
}

#[test]
fn if_equ_compares_numeric_and_string_operands() {
    check_output(
        "if 0x10 equ 16 (echo hexadecimal) else (echo no)\n\
         if 10 equ 10 (echo equal) else (echo no)\n\
         if 2 equ 3 (echo no) else (echo unequal)\n\
         if \"02\" equ 2 (echo no) else (echo quoted)\n",
        "hexadecimal\nequal\nunequal\nquoted\n",
    );
}

#[test]
fn if_neq_compares_numeric_and_string_operands() {
    check_output(
        "if 2 neq 3 (echo unequal) else (echo no)\n\
         if 10 neq 10 (echo no) else (echo equal)\n\
         if 0x10 neq 15 (echo hexadecimal) else (echo no)\n\
         if \"02\" neq 2 (echo quoted) else (echo no)\n",
        "unequal\nequal\nhexadecimal\nquoted\n",
    );
}

#[test]
fn if_leq_compares_numeric_and_string_operands() {
    check_output(
        "if 10 leq 10 (echo equal) else (echo no)\n\
         if 2 leq 10 (echo less) else (echo no)\n\
         if 10 leq 2 (echo no) else (echo greater)\n\
         if \"2\" leq \"10\" (echo no) else (echo quoted)\n\
         if 0x10 leq 16 (echo hexadecimal) else (echo no)\n",
        "equal\nless\ngreater\nquoted\nhexadecimal\n",
    );
}

#[test]
fn if_gtr_compares_numeric_and_string_operands() {
    check_output(
        "if 10 gtr 2 (echo greater) else (echo no)\n\
         if 10 gtr 10 (echo no) else (echo equal)\n\
         if 2 gtr 10 (echo no) else (echo lower)\n\
         if \"2\" gtr \"10\" (echo quoted) else (echo no)\n\
         if 0x10 gtr 15 (echo hexadecimal) else (echo no)\n",
        "greater\nequal\nlower\nquoted\nhexadecimal\n",
    );
}

#[test]
fn if_geq_compares_numeric_and_string_operands() {
    check_output(
        "if 10 geq 10 (echo equal) else (echo no)\n\
         if 10 geq 2 (echo greater) else (echo no)\n\
         if 2 geq 10 (echo no) else (echo lower)\n\
         if \"2\" geq \"10\" (echo quoted) else (echo no)\n\
         if 0x10 geq 16 (echo hexadecimal) else (echo no)\n",
        "equal\ngreater\nlower\nquoted\nhexadecimal\n",
    );
}

#[test]
fn if_cmdextversion_checks_the_supported_extension_version() {
    check_output(
        "if cmdextversion 2 (echo extensions) else (echo no)\n\
         if cmdextversion 3 (echo no) else (echo newer)\n\
         if not cmdextversion 3 (echo disabled-at-three) else (echo no)\n",
        "extensions\nnewer\ndisabled-at-three\n",
    );
}

#[test]
fn simple_for_repeats_a_literal_command() {
    check_output(
        "for %i in (a,b;c d) do echo [%i][%I]\nsh -c \"exit 7\"\n\
         for %i in () do echo skipped\necho [%errorlevel%]\n",
        "[a][%I]\n[b][%I]\n[c][%I]\n[d][%I]\n[0]\n",
    );
}

#[test]
fn for_help_uses_one_shared_help_source() {
    let direct = session("for /?\n");
    assert!(direct.stdout.starts_with(b"FOR %x IN (set) DO command\n"));
    let text = String::from_utf8_lossy(&direct.stdout);
    assert!(!text.contains("batch %%x,"));
    for parameter in [
        "%x", "set", "/D", "/R root", "/L", "tokens=", "delims=", "skip=", "eol=", "usebackq",
        "%~", "set", "/D", "/R root", "/L", "tokens=", "delims=", "skip=", "eol=", "usebackq",
    ] {
        assert!(text.contains(parameter), "missing {parameter}");
    }
    assert_eq!(direct.stderr, "");
}

#[test]
fn for_owns_the_rest_of_its_command_line() {
    check_output(
        "for %i in (a b) do echo [%i]& echo [z]\n",
        "[a]\n[z]\n[b]\n[z]\n",
    );
}

#[test]
fn for_l_counts_in_both_directions() {
    check_output(
        "for /l %i in (1,1,3) do echo [%i]\n\
         for /l %i in (3,-1,1) do echo [%i]\n\
         for /l %i in (1,1,0) do echo skipped\n\
         for /l %i in (4,2,4) do echo [%i]\n",
        "[1]\n[2]\n[3]\n[3]\n[2]\n[1]\n[4]\n",
    );
}

#[test]
fn exit_ends_the_session_with_a_status() {
    assert_eq!(session("exit 3\necho no\n").status, 3);
    assert_eq!(session("exit /b 4\n").status, 4);
    assert_eq!(session("sh -c \"exit 5\"\nexit\n").status, 5);
    assert_eq!(session("sh -c \"exit 6\"\n").status, 6);
}

#[test]
fn if_help_uses_one_shared_help_source() {
    let direct = session("if /?\n");
    assert!(direct
        .stdout
        .starts_with(b"IF [NOT] EXIST name (command)\n"));
    let text = String::from_utf8_lossy(&direct.stdout);
    for parameter in [
        "NOT",
        "EXIST",
        "ERRORLEVEL",
        "DEFINED",
        "CMDEXTVERSION",
        "/I",
        "EQU NEQ",
        "LSS LEQ GTR GEQ",
        "(command)",
        "ELSE",
    ] {
        assert!(text.contains(parameter), "missing {parameter}");
    }
    assert_eq!(direct.stderr, "");
}

#[test]
fn cd_help_uses_one_shared_help_source() {
    let direct = session("cd /?\n");
    let chdir = session("chdir /?\n");
    assert!(direct.stdout.starts_with(b"CD [/D] [path]\n"));
    assert_eq!(chdir.stdout, direct.stdout);
    for output in [direct, chdir] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn echo_help_uses_one_shared_help_source() {
    let direct = session("echo /?\n");
    assert!(direct.stdout.starts_with(b"ECHO [ON | OFF | text]\n"));
    assert_eq!(direct.stderr, "");
}

#[test]
fn doskey_help_uses_one_shared_help_source() {
    let direct = session("doskey /?\n");
    assert!(direct
        .stdout
        .starts_with(b"Edits command lines, recalls Windows commands"));
    assert_eq!(direct.stderr, "");
    let bare = session("doskey\n");
    assert_eq!(bare.stdout, b"");
    assert_eq!(bare.stderr, "");
    let utility = session("help doskey\n");
    assert_eq!(utility.stdout, direct.stdout);
    assert_eq!(utility.stderr, "");
}

#[test]
fn attrib_help_uses_command_owned_help() {
    let direct = session("attrib /?\n");
    let utility = session("help attrib\n");
    assert!(direct.stdout.starts_with(b"ATTRIB [+H | -H]"));
    assert_eq!(utility.stdout, direct.stdout);
}

#[test]
fn doskey_listsize_rejects_invalid_counts() {
    for request in [
        "doskey /listsize=0\n",
        "doskey /listsize=10001\n",
        "doskey /listsize=x\n",
    ] {
        let output = session(request);
        assert!(output.stderr.contains("Invalid DOSKEY /LISTSIZE value."));
        assert_eq!(output.status, 1);
    }
}

#[test]
fn set_help_uses_one_shared_help_source() {
    let direct = session("set /?\n");
    assert!(direct.stdout.starts_with(b"SET [prefix]\n"));
    assert_eq!(direct.stderr, "");
    let arithmetic = session("set /a 1+1\n");
    assert!(arithmetic
        .stderr
        .contains("SET /A and SET /P are not supported yet."));
}

#[test]
fn exit_help_does_not_end_the_session() {
    let output = session("exit /?\necho continued\n");
    assert!(output.stdout.starts_with(b"EXIT [/B] [status]\n"));
    assert!(output.stdout.ends_with(b"continued\n"));
    assert_eq!(output.stderr, "");
}

#[test]
fn call_help_uses_one_shared_help_source() {
    let direct = session("call /?\n");
    let utility = session("help call\n");
    assert!(direct
        .stdout
        .starts_with(b"CALL command\nCALL :label [arguments]\n"));
    assert_eq!(utility.stdout, direct.stdout);
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn mklink_help_uses_one_shared_help_source() {
    let direct = session("mklink /?\n");
    let utility = session("help mklink\n");
    let bare = session("mklink\n");
    assert!(direct.stdout.starts_with(b"Creates a symbolic link.\n"));
    assert_eq!(bare.stdout, direct.stdout);
    assert_eq!(bare.stderr, "");
    assert_eq!(utility.stdout, direct.stdout);
    assert_eq!(direct.stderr, "");
    assert_eq!(utility.stderr, "");
}

#[test]
fn xcopy_help_resolves_the_external_module() {
    let direct = session("xcopy /?\n");
    let utility = session("help xcopy\n");
    assert!(direct
        .stdout
        .starts_with(b"XCOPY source target [/S] [/E] [/Y] [/Q]\n"));
    assert_eq!(utility.stdout, direct.stdout);
    assert_eq!(direct.stderr, "");
    assert_eq!(utility.stderr, "");
}

#[test]
fn setlocal_help_uses_one_shared_help_source_without_changing_scope() {
    let direct_setlocal = session("set v=before\nsetlocal /?\nset v=after\necho [%v%]\n");
    let direct_endlocal = session("endlocal /?\necho continued\n");
    let utility_setlocal = session("help setlocal\n");
    let utility_endlocal = session("help endlocal\n");
    let page = &direct_setlocal.stdout[..direct_setlocal.stdout.len() - b"[after]\n".len()];
    assert!(page.starts_with(b"SETLOCAL [ENABLEDELAYEDEXPANSION | DISABLEDELAYEDEXPANSION]\n"));
    assert_eq!(utility_setlocal.stdout, page);
    assert_eq!(utility_endlocal.stdout, page);
    assert!(direct_endlocal.stdout.starts_with(page));
    assert!(direct_setlocal.stdout.ends_with(b"[after]\n"));
    assert!(direct_endlocal.stdout.ends_with(b"continued\n"));
    for output in [
        direct_setlocal,
        direct_endlocal,
        utility_setlocal,
        utility_endlocal,
    ] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn goto_help_uses_one_shared_help_source_without_jumping() {
    let direct = session("goto /?\necho continued\n");
    let utility = session("help goto\n");
    assert!(direct.stdout.starts_with(b"GOTO label\n"));
    let page = &direct.stdout[..direct.stdout.len() - b"continued\n".len()];
    assert_eq!(utility.stdout, page);
    assert!(direct.stdout.ends_with(b"continued\n"));
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn shift_help_uses_one_shared_help_source() {
    let direct = session("shift /?\n");
    let utility = session("help shift\n");
    assert!(direct.stdout.starts_with(b"SHIFT [/n]\n"));
    assert_eq!(utility.stdout, direct.stdout);
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn rem_help_uses_one_shared_help_source() {
    let direct = session("rem /?\necho continued\n");
    let utility = session("help rem\n");
    assert!(direct.stdout.starts_with(b"REM text\n"));
    let page = &direct.stdout[..direct.stdout.len() - b"continued\n".len()];
    assert_eq!(utility.stdout, page);
    assert!(direct.stdout.ends_with(b"continued\n"));
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
    check_output(
        "false\nrem /? is still a comment\necho [%errorlevel%]\n",
        "[1]\n",
    );
}

#[test]
fn type_help_uses_one_shared_help_source() {
    let direct = session("type /?\n");
    let utility = session("help type\n");
    assert!(direct
        .stdout
        .starts_with(b"TYPE [drive:][path]file [...]\n"));
    assert_eq!(utility.stdout, direct.stdout);
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn dir_help_uses_one_shared_help_source() {
    let direct = session("dir /?\n");
    let utility = session("help dir\n");
    assert!(direct
        .stdout
        .starts_with(b"Displays a list of files and subdirectories in a directory.\n"));
    assert_eq!(utility.stdout, direct.stdout);
    let text = String::from_utf8_lossy(&direct.stdout);
    for flag in [
        "/A", "/B", "/C", "/-C", "/D", "/L", "/N", "/O", "/P", "/Q", "/R", "/S", "/T", "/W", "/X",
        "/4",
    ] {
        assert!(text.contains(flag), "missing {flag}: {text}");
    }
    for unaccepted_flag in [] as [&str; 0] {
        assert!(
            !text.contains(&format!("{unaccepted_flag}  ")),
            "unexpected {unaccepted_flag}"
        );
    }
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn del_help_uses_one_shared_help_source() {
    let direct_del = session("del /?\n");
    let direct_erase = session("erase /?\n");
    let utility_del = session("help del\n");
    let utility_erase = session("help erase\n");
    assert!(direct_del.stdout.starts_with(
        b"DEL [/F] [/P] [/Q] file [...]\n\
DEL [/F] [/P] [/Q] [/S] pattern [...]"
    ));
    assert_eq!(direct_erase.stdout, direct_del.stdout);
    assert_eq!(utility_del.stdout, direct_del.stdout);
    assert_eq!(utility_erase.stdout, direct_del.stdout);
    for output in [direct_del, direct_erase, utility_del, utility_erase] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn del_help_lists_force_and_quiet_switches() {
    let direct = session("del /?\n");
    let text = String::from_utf8_lossy(&direct.stdout);
    assert!(text.contains("/F"));
    assert!(text.contains("/Q"));
}

#[test]
fn move_help_uses_one_shared_help_source() {
    let direct = session("move /?\n");
    let utility = session("help move\n");
    assert!(direct
        .stdout
        .starts_with(b"MOVE [/Y | /-Y] source target\n"));
    assert_eq!(utility.stdout, direct.stdout);
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn copy_help_uses_one_shared_help_source() {
    let direct = session("copy /?\n");
    let utility = session("help copy\n");
    assert!(direct
        .stdout
        .starts_with(b"COPY [/A | /B] [/V] [/Y | /-Y] source[+source ...] [target]\n"));
    assert_eq!(utility.stdout, direct.stdout);
    let text = String::from_utf8_lossy(&direct.stdout);
    for parameter in [
        "source",
        "target",
        "/A",
        "0x1A",
        "/B",
        "/V",
        "/Y",
        "* or ?",
        "existing directory",
        "source[+source ...]",
    ] {
        assert!(text.contains(parameter), "missing {parameter}");
    }

    assert!(!text.contains("Options, wildcards"));
    for output in [direct, utility] {
        assert_eq!(output.stderr, "");
    }
}

#[test]
fn ren_help_uses_one_command_owned_source() {
    let direct = session("ren /?\n");
    let alias = session("rename /?\n");
    let utility = session("help ren\n");
    assert!(direct
        .stdout
        .starts_with(b"REN [drive:][path]old-name new-name\n"));
    for output in [alias, utility] {
        assert_eq!(output.stdout, direct.stdout);
        assert_eq!(output.stderr, "");
    }

    assert_eq!(direct.stderr, "");
}

#[test]
fn md_and_rd_help_are_command_owned_and_aliased() {
    for (direct, alias, utility) in [
        ("md /?\n", "mkdir /?\n", "help md\n"),
        ("rd /?\n", "rmdir /?\n", "help rd\n"),
    ] {
        let direct = session(direct);
        let alias = session(alias);
        let utility = session(utility);
        assert_eq!(alias.stdout, direct.stdout);
        assert_eq!(utility.stdout, direct.stdout);
        for output in [direct, alias, utility] {
            assert_eq!(output.stderr, "");
        }
    }
}

#[test]
fn help_utility_loads_the_external_command_module() {
    let direct = session("set /?\n");
    let bare = session("help set\n");
    let explicit = session("help.exe set\n");
    assert_eq!(bare.stdout, direct.stdout);
    assert_eq!(explicit.stdout, direct.stdout);
    assert_eq!(bare.stderr, "");
    assert_eq!(explicit.stderr, "");
    assert_eq!(bare.status, 0);
    assert_eq!(explicit.status, 0);
}

#[test]
fn help_without_a_topic_lists_available_internal_commands() {
    let output = session("help\n");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.starts_with("CMD internal commands are:\n"));
    for command in [
        "CALL",
        "CD CHDIR",
        "COPY",
        "DEL ERASE",
        "DIR",
        "ECHO",
        "ENDLOCAL",
        "EXIT",
        "FOR",
        "GOTO",
        "IF",
        "MD MKDIR",
        "MOVE",
        "RD RMDIR",
        "REM",
        "REN RENAME",
        "SET",
        "SETLOCAL",
        "SHIFT",
        "TYPE",
    ] {
        assert!(
            text.lines().any(|line| line.starts_with(command)),
            "{command}: {text}"
        );
    }
    assert_eq!(output.stderr, "");
    assert_eq!(output.status, 0);
}

#[test]
fn unknown_help_topic_reports_error_and_status() {
    for command in [
        "help no-such-command\n",
        "help.exe no-such-command\n",
        "help.exe /unknown\n",
    ] {
        let output = session(command);
        assert_eq!(output.stdout, b"");
        assert_eq!(output.stderr, "No help is available for this command.\n");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn module_help_request_uses_shared_argument_parser() {
    let output = session("help.exe /?\n");
    let bare = session("help.exe\n");
    assert_eq!(output.stdout, bare.stdout);
    assert_eq!(output.stderr, "");
    assert_eq!(output.status, 0);
}

#[test]
fn help_com_is_not_an_installed_command() {
    let output = session("help.com\n");
    assert!(output.stderr.contains("'help.com' is not recognized"));
}

#[test]
fn unknown_programs_and_unsupported_syntax_are_reported() {
    let output = session("no-such-program x\necho & & b\necho after\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "after\n");
    for message in ["'no-such-program' is not recognized", "& was unexpected"] {
        assert!(output.stderr.contains(message), "{}", output.stderr);
    }
}

#[test]
fn pipes_stream_large_binary_data_and_end_early_readers() {
    check_output("head -c 1000000 /dev/zero | cat | wc -c\n", "1000000\n");
    check_output("yes | head -n 1\n", "y\n");
    check_output("printf \\000\\377 | od -An -tx1\n", " 00 ff\n");
    // Internal commands write to a reader that has gone.
    check_output("(echo a& echo b) | true\necho after\n", "after\n");
}

#[test]
fn oversized_pipelines_are_rejected_before_any_part_runs() {
    let within_limit = format!("{}echo complete\n", "echo x | ".repeat(63));
    check_output(&within_limit, "complete\n");

    let too_large = format!("{}echo should-not-run\n", "echo x | ".repeat(64));
    let output = session(&too_large);
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("pipeline"), "{}", output.stderr);
}

#[test]
fn a_part_of_a_pipe_cannot_change_the_session() {
    check_output("cd /tmp\ncd / | cat\nexit 9 | cat\ncd\n", "A:\\tmp\n");
}

#[test]
fn redirections_apply_to_one_command_and_report_failures() {
    // `2>nul` comes too late here: the file is opened first.
    let output =
        session("echo x >NUL\ncat <no-such-file 2>nul\necho y >/no/such/file\necho after\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "after\n");
    for message in [
        "cannot find the file specified",
        "cannot find the path specified",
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
    for line in [
        "sh -c \"echo ready; exec sleep 30\"",
        "sh -c \"echo ready; exec sleep 30\" | cat",
    ] {
        check_termination(line);
    }
}

fn check_termination(command_line: &str) {
    let mut command = bat(&[]);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut process = Running(command.spawn().expect("start bat"));
    let mut input = process.0.stdin.take().unwrap();
    input
        .write_all(format!("{command_line}\necho no\n").as_bytes())
        .unwrap();
    let mut output = BufReader::new(process.0.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    process.signal(libc::SIGTERM);
    assert_eq!(process.exit_code(), Some(143));
    line.clear();
    output.read_to_string(&mut line).unwrap();
    assert_eq!(line, "");
}
