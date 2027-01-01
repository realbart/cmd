# Batch execution and flow control

**Result:** Execute `.bat` and `.cmd` files, tracking source position and
call frames. Implement the selected profile's `CALL`, `GOTO`, labels,
`IF`, `FOR`, `SHIFT`, `EXIT`, `REM`, echo and batch invocation semantics,
including nested invocation, direct transfer versus `CALL`, and cleanup.

`SHIFT` drops `%0` and moves each later parameter down by one; `SHIFT /n`
(n from 0 to 9) leaves `%0` to `%(n-1)` alone. It changes only the parameters
of the running batch file, never `%*`, and does nothing outside batch files.

A line that starts with `:` is a label or comment and is not run. `GOTO label`
continues after the first label of that name, compared without regard to case;
text after the label name is ignored. `GOTO :EOF` leaves the batch file and
keeps the error level. A `GOTO` stops the rest of its line. A missing label
reports "The system cannot find the batch label specified - NAME", sets the
error level to 1 and ends the batch file.

`IF left==right (command) ELSE (command)` compares the expanded operands and
runs exactly one parenthesised block. The current implementation covers this
case-sensitive equality form, `/I` case-insensitive equality, the
`ERRORLEVEL n` threshold condition, ordinary-path `EXIST`, `NOT` inversion and
`DEFINED` variable checks, `CMDEXTVERSION n`, the `LSS`, `LEQ`, `EQU`, `NEQ`,
`GTR` and `GEQ` operators and multiline block syntax only; wildcards and command
extensions remain unsupported. Windows 11 evidence is recorded in
[the round-2 observations](10-windows-11-observations.md#round-2-partial-groups-1-5-up-to-copy).

**Acceptance:** Reference-based tests cover parameters beyond nine, SHIFT,
missing/duplicate labels, recursion, subroutines where supported, early exit,
conditional flow, errors and CRLF/LF. Infinite loops terminate under harness
timeouts; do not invent a 16-level nesting limit without evidence.

## Still open for partially implemented commands

- **CALL:** missing non-batch targets, quoting/redirection, recursion limits and
  remaining non-batch expansion details; batch path modifiers now use the
  shared virtual path service. Runtime `CALL /?` and HELP registration.
- **GOTO:** malformed input beyond the basic forms. First duplicate labels,
  backwards jumps and runtime help are implemented.
- **SHIFT:** invalid-option behavior, all `/n` boundaries, `%*` stability and
  runtime `SHIFT /?` / HELP.
- **EXIT:** malformed/overflowing status and `/B` outside batch; runtime
  `EXIT /?` / HELP.
- **FOR:** grouped/multiline/nested bodies, ordinary-set wildcards/modifiers,
  batch modifiers, `/F` command/string/backquote sources and remaining options.
- **IF:** unparenthesised command bodies, `EXIST` device/wildcard details and
  numeric overflow; runtime help is implemented.

## Observed on Windows 11 (10.0.26200.10251)

The cases below were run with `tests/windows/open-questions.cmd` on a real
cmd.exe. The code is shown as the script ran it; the output is what cmd.exe
printed. They are the reference for the points they cover.

- `EXIT /B` without a number keeps the error level (wine gave 0).

  ```
  echo exit /b>q01.bat
  cmd /c exit 5
  call q01.bat
  echo [%errorlevel%]
  ```
  Output: `[5]`

- With echo on, every displayed batch command is preceded by one empty line and
  followed by one trailing blank. The prompt is shown in front of it. `@`
  lines, and the lines run by `echo off` itself, show no empty line. Output of
  the command follows directly. (`q02.bat` holds `echo hi`, `@echo hidden`,
  `rem remark`, `echo off`, `echo quiet`; each output line is shown between
  brackets, with its line number.)

  ```
  cmd /d /c "set prompt=$G& echo on& call q02.bat" > q02.txt 2>&1
  ```
  Output:
  ```
  1:[]
  2:[>echo hi ]
  3:[hi]
  4:[hidden]
  5:[]
  6:[>rem remark ]
  7:[]
  8:[>echo off ]
  9:[quiet]
  ```

- A label may be preceded by blanks and is still found (wine did not find it).

  ```
  @echo off
  goto lbl
  echo A: label not found, the line after GOTO ran
     :lbl
  echo B: label found
  ```
  Output: `B: label found`

- A missing label prints the text below on standard error, sets the error
  level to 1 and ends the batch file; the line after the `GOTO` does not run.

  ```
  @echo off
  goto nowhere
  echo still running
  ```
  Standard error: `The system cannot find the batch label specified - nowhere`,
  error level `1`.

- `GOTO` outside a batch file with a missing label prints nothing and does not
  stop the rest of the line; without a label it prints nothing and sets the
  error level to 1.

  ```
  cmd /c "goto nowhere & echo after" 2>&1
  cmd /c "goto" 2>&1
  ```
  Output: `after`; error level after the first `[0]`, after the second `[1]`.

- Labels are compared over their whole name (`abcdefghij1` and `abcdefghij2`
  are different labels).

  ```
  @echo off
  goto abcdefghij2
  echo skipped
  :abcdefghij1
  echo reached 1
  goto :eof
  :abcdefghij2
  echo reached 2
  ```
  Output: `reached 2`

- `SHIFT` with an unknown option prints `Invalid parameter to SHIFT command`,
  sets the error level to 1 and shifts nothing. A plain `SHIFT` outside a batch
  file is accepted.

  ```
  @echo off
  shift /x
  echo [%0] [%1] [%2] [%errorlevel%]
  ```
  Run as `call q09.bat p q`. Output: `Invalid parameter to SHIFT command` and
  `[q09.bat] [p] [q] [1]`. `cmd /c "shift & if errorlevel 1 (echo failed) else echo accepted"`
  prints `accepted`.

- A batch file started by another batch file without `CALL` does not return:
  the rest of the first file never runs.

  ```
  rem q10a.bat                rem q10b.bat
  @echo off                   @echo off
  echo in a                   echo in b
  q10b.bat
  echo back in a
  ```
  Run as `call q10a.bat`. Output: `in a`, `in b`.

- A batch file with LF-only line endings runs, and its labels and `GOTO` work.

  ```
  @echo off
  echo one
  goto skip
  echo not skipped
  :skip
  echo two
  ```
  Output: `one`, `two`.

### Round 2 additions (`tests/windows/open-questions-2.cmd`)

Details in [11-windows-11-observations-round-2.md](11-windows-11-observations-round-2.md).

- `CALL :label args` runs the label as a subroutine: `%0` is `:label`, `%1`...
  are the call arguments, `%~f0` is still the batch file, `exit /b n` or
  `goto :eof` returns to the line after the `CALL`. `CALL :nope` with a missing
  label prints the missing-label text, sets error level 1 and the batch file
  **continues** (unlike a plain `GOTO`, which ends the batch file).
- A caret at the end of a batch line joins the next line (`echo a ^` + `b`
  gives `a b`; `echo c^` + `d` gives `cd`; also inside `(...)` and after `&`).
  A continuation followed by an empty line is not understood well enough yet.
- A UTF-8 byte order mark is not skipped: the first line becomes `EF BB BF`
  plus the command, which is not recognized (error text with the cp437
  characters `∩╗┐`), and the batch file goes on with the next line.
- `%0` for a file found through PATH is the name as typed (`p4`), `%~f0` and
  `%~dp0` give the location where it was found (the directory with a trailing
  backslash). A quoted name keeps its quotes in `%0`.
- Percent handling in a batch: `%%` gives `%`, `%1` through `%9` expand,
  `%nope%` disappears, a single `%` before the end of a word is dropped
  (`echo 100%` prints `100`, `echo a%b` prints `ab`, a lone `%` leaves `echo`
  alone, which prints `ECHO is off.`).
- A missing `goto` label or `call :label` target gives the same text; the
  exit code of `exit /b 5` at the end of a batch file is kept as the error
  level seen by the caller.
