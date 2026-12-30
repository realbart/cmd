# Observed on Windows 11: interpreter behavior

Recorded with `tests/windows/open-questions.cmd` on Windows 11 (10.0.26200.10251),
code page 437, `en-US`. Each case lists the command line as run inside its own
`cmd /d /c` (unless stated) and the output between brackets, one line each. The
outputs are the reference. DIR has its own file in
`08-command-catalogue-and-utilities/windows-11-dir-observations.md`; earlier
findings (`EXIT /B`, echo display, labels, `SHIFT`, `SETLOCAL`, delayed
expansion) are in 03, 04 and 05 of this folder.

## Operators and `REM`

- `&&` binds tighter than `||`: `cmd /c "echo 1 || echo 2 && echo 3"` prints
  only `1`.
- `REM` swallows the rest of its line, including `&`:
  `cmd /c "rem&echo X"` and `cmd /c "rem x&echo Y"` print nothing.
- `exit /b 3 & echo not reached` run by `cmd /c`: nothing is printed and the
  error level is 3. `(exit /b 0) || echo X && echo Y` run by `cmd /c` prints
  nothing either, because `exit /b` ends the `cmd /c` itself.

## `SETLOCAL` and nesting

- A batch file that runs `setlocal`, `cd sub` and ends restores the directory.
- A batch file that calls itself (`set /a n+=1`, `if %n% lss 150 call q16.bat`)
  reaches depth 150 without error; there is no limit near 100. A limit in bat is
  its own choice.

## Exit codes

- `exit` (without `/b`) inside a called batch file after `setlocal` ends the
  whole `cmd /c` with that code (`exit 7` gives 7) and nothing after it runs.
  `exit /b 7` in the same place returns to the caller, which goes on (`after` is
  printed); the error level is then the one of the last command.
- Error levels seen as the exit code of `cmd /c`: `exit -1` gives `-1`,
  `exit 256` gives `256`, `exit 2147483648` gives `-2147483648`, `exit abc`
  gives `0`, `exit /b -5` gives `-5`, a missing command, `type nope.txt`,
  `dir nope`, `cd nope` and `set nope_x` give `1`, `echo a& exit /b` gives `0`.
  `set /a n=5/0` prints `Divide by zero error.` and gives `1073750993`.

## Input from a file and prompt

- `cmd /d < q19.in > q19.out 2>&1` with `echo one` and `echo two`, no `exit`:
  error level 0 and

  ```
  [Microsoft Windows [Version 10.0.26200.10251]]
  [(c) Microsoft Corporation. All rights reserved.]
  []
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>echo one]
  [one]
  []
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>echo two]
  [two]
  []
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>]
  ```
  The prompt is followed by the command text as read, the output follows on
  the next line, and a blank line comes after each output. At the end of the
  input one more prompt is printed and the session ends.
- `cmd /d /k < q17.in > q17.out 2>&1` with the input lines (empty line,
  `prompt $P$G`, `cd sub`, `echo off`, `echo hi`, `exit`):

  ```
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>]
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>prompt $P$G]
  []
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions>cd sub]
  []
  [C:\Users\bart\AppData\Local\Temp\bat-open-questions\sub>echo off]
  [echo hi]
  [hi]
  [exit]
  ```
  There is no banner here. After `echo off` the commands are still shown, but
  without a prompt.
- A Ctrl+Z (byte 26) between two input lines does not end the input: both
  `echo one` and `echo two` run (the prompt of the Ctrl+Z line is printed
  empty).
- `pause < nul` and `echo x| pause` print `[Press any key to continue . . . ]`
  (no line break) and return at once with error level 0.

## Built-in messages

```
echo                      [ECHO is on.]
echo off& echo            [ECHO is off.]
echo.  echo/  echo:       [ ]        (one blank)
set nonexistent_var       [Environment variable nonexistent_var  not defined]   level 1
set zz1=1& set ZZ0=2& set zz2=3& set zz
                          [ZZ0=2] [zz1=1] [zz2=3]   (sorted by name, case-insensitive; case kept)
set a = b& set a          [a = b] then every variable starting with a/A
                          (the name is `a ` and the value ` b`)
set x=1 & set x           [x=1 ]       (the trailing blank belongs to the value)
set /a n=7/2& set n       [3n=3] ...   (the result is printed without a line break)
set /a n=0x10             16 ; 010 gives 8 ; 2147483647+1 gives -2147483648
cd                        [C:\Users\bart\AppData\Local\Temp\bat-open-questions]
cd nope                   [The system cannot find the path specified.]   level 1
nosuchcommand             ['nosuchcommand' is not recognized as an internal or external command,]
                          [operable program or batch file.]   (level 1 as the exit code of cmd /c)
type nope.txt             [The system cannot find the file specified.]   level 1
vol                       [ Volume in drive C is Windows] [ Volume Serial Number is D6CF-E5FC]
md d\sub                  [A subdirectory or file d\sub already exists.]   level 1
rd nope                   [The system cannot find the file specified.]   level 2
del nope.txt              [Could Not Find C:\Users\bart\AppData\Local\Temp\bat-open-questions\nope.txt]   level 0
copy nope.txt x.txt       [The system cannot find the file specified.]   level 1
copy d\lower.txt d\copy.txt   [        1 file(s) copied.]
ren nope.txt y.txt        [The system cannot find the file specified.]   level 1
title x                   (no output)
ver                       [] [Microsoft Windows [Version 10.0.26200.10251]]   (a blank line first)
```

## Batch parameters (`q27.bat`, called with `call`)

- `call q27.bat a=b,c;d e f`: `%0`..`%5` are `q27.bat`, `a`, `b`, `c`, `d`, `e`;
  `%*` is `a=b,c;d e f`; `%10` is `a0` (that is `%1` followed by `0`).
- `%0` is shown as typed: `q27.bat`, `q27` (no extension), `Q27.BAT`,
  `.\q27.bat`.
- Modifiers on `%0` for `q27.bat` in `C:\Users\bart\AppData\Local\Temp\bat-open-questions`:
  `%~n0` `q27`, `%~x0` `.bat`, `%~nx0` `q27.bat`, `%~d0` `C:`, `%~p0`
  `\Users\bart\AppData\Local\Temp\bat-open-questions\`, `%~dp0` the same with
  `C:`, `%~f0` the full path, `%~s0` `C:\Users\bart\AppData\Local\Temp\BAT-OP~1\q27.bat`,
  `%~z0` `285`, `%~t0` `12/30/2026 02:16 PM`, `%~a0` `--a--------`,
  `%~$PATH:0` empty (the file is not on the PATH, but a call as `.\q27.bat`
  gives the full path).
- `%~1`, `%~f1`, `%~nx1`, `%~pn1` of `d\sub`: `d\sub`, the full path under the
  current directory, `sub`, and the path without drive. They work on names that
  do not exist (`a` gives `...\a`).

## Program resolution

- `p1` with `p1.bat` and `p1.cmd` in the current directory runs the `.bat`
  (the order of `PATHEXT`); `p1.cmd` and `P1.BAT` run exactly that file.
- A file in the current directory wins over the same name on the PATH
  (`p2`); a file only on the PATH is found (`p3`), also after `cd d`.
- `set PATHEXT=.EXE& p1` gives the `not recognized` message and level 1;
  `set PATHEXT=.CMD;.BAT& p1` runs the `.cmd`; `set PATHEXT=& p1` still runs the
  `.bat`. `.\p1` and `d\sub\p3` (a relative path without extension) are found.

## Redirection

- `echo hi>r1.txt` writes `hi` (no trailing blank); `echo hi > r1.txt` writes
  `hi ` with a trailing blank.
- `echo 1>r2.txt` redirects handle 1 of an `echo` without text: the file holds
  `ECHO is on.`. `echo a 2>r2.txt` prints `a ` (with the blank) and `2>` does
  not become part of the text.
- `echo a&b` prints `a` and then `'b' is not recognized ...`; `(echo a& echo b)
  > r3.txt` writes both lines; `type nul > r4.txt` creates an empty file;
  `dir /b nope 2> r5.txt` writes `File Not Found` into the file; `>>` appends
  (`x`, `y`); `type r6.txt > r6.txt` prints nothing; `echo a>nul& echo b`
  prints `b ` (the trailing blank stays).
- `echo hi | findstr h` prints `hi ` (with the blank).
- `echo a >&2` prints `a  ` to standard error (two blanks).
- At the command line (`cmd /c`), an undefined variable stays as typed:
  `echo [%nonexist%] [%errorlevel%]` prints `[%nonexist%] [0]`.
- The caret cases of the run are not valid: the carets were doubled by the
  harness. They still show that `echo a^^&b` prints `a^` and then runs `b`.

## Variables in a batch file (`q31.bat`)

```
set Ab=1                   echo [%AB%] [%ab%]            [1] [1]
set | findstr /b /i ab=    [Ab=1]    (after set Ab=2: [Ab=2])
set "v=hello world"
echo [%v:world=there%] [%v:~3%] [%v:~-3%] [%v:~2,4%] [%v:~0,-2%]
                           [hello there] [lo world] [rld] [llo ] [hello wor]
echo [%v:*o=X%] [%v:O=0%] [%v:~20%] [%v:~-20%] [%v:~3,0%]
                           [X world] [hell0 w0rld] [] [hello world] []
echo [%undefined%] [%undefined:a=b%] [%undefined:~1%]
                           [] [a=bundefined:~1]    (odd: undefined names with a modifier)
set errorlevel=9
echo [%errorlevel%]        [9]
cmd /c exit 3
echo [%errorlevel%]        [9]    (a variable named errorlevel overrides the real one)
set errorlevel=
cmd /c exit 4
echo [%errorlevel%]        [4]
echo [%=exitcode%]         [00000004]  (eight hex digits)
```

- Replacement is case-insensitive (`%v:O=0%` also replaces the `o` in
  `world`); `%v:*o=X%` replaces everything up to the first `o`.
- A start beyond the length (`~20`) gives an empty string; a negative start
  beyond it (`~-20`) gives the whole value.

## Interactive session (typed at the prompt)

Typed by hand at a `cmd.exe` prompt (an extra blank line before each prompt comes
from the prompt setting of that session):

```
C:\Users\bart\Desktop>echo echo hi > hi.cmd
C:\Users\bart\Desktop>hi.cmd

C:\Users\bart\Desktop>echo hi
hi
C:\Users\bart\Desktop>pasue 2
'pasue' is not recognized as an internal or external command,
operable program or batch file.
C:\Users\bart\Desktop>echo %errorlevel%
9009
C:\Users\bart\Desktop>pause 2
Press any key to continue . . .
C:\Users\bart\Desktop>echo %errorlevel%
9009
C:\Users\bart\Desktop>hi.cmd

C:\Users\bart\Desktop>echo hi
hi
C:\Users\bart\Desktop>echo %errorlevel%
9009
```

- A missing command at the prompt sets the error level to 9009 (as an exit code
  of `cmd /c` it was 1).
- `PAUSE` ignores its arguments and leaves the error level alone; so does a batch
  file that only runs `echo` (`9009` stays `9009`).
- `set errorlevel=0` creates a variable that overrides the real error level.
- `hi.bat` containing `pause`, interrupted with Ctrl+C at the pause, prints
  `Terminate batch job (Y/N)?`; after `y` the prompt returns and the error level
  is unchanged. After `n` the batch file continues (here it ended after the
  `pause`) and the error level is unchanged too. Measured from `cmd /c exit 42`:
  after a normal key press, after `n` and after `y` the error level stayed `42`;
  an earlier run kept `9009` the same way.

## Round 2 (partial: groups 1-5 up to COPY)

Each command ran as `cmd /d /c "..."` with stdin from `nul`. Windows 11
10.0.26200.10251.

- Carets: `echo a^&b` -> `a&b `; `a^^b` -> `a^b `; `"a^&b"` keeps the caret;
  `a^<b^>c` -> `a<b>c `; `a ^| b` -> `a | b `. `echo 100%` -> `100% `.
- Every `echo text` before `&`/`|` leaves its trailing blank: `echo a & echo b`
  gives `a ` and `b `.
- Operators: `exit 0 || echo X && echo Y` prints nothing (when the `||`
  branch is skipped the `&&` is skipped too); `exit 1 && echo X || echo Y`
  prints `Y `; `exit 1 && echo X & echo Z` prints `Z `;
  `echo 1 && echo 2 || echo 3` prints `1 ` and `2 `;
  `exit 1 || echo 2 || echo 3 && echo 4` prints only `2 `.
  The error level after these `cmd /c` lines is 0.
- IF: `if "a"=="A"` is case sensitive, `/i` ignores case. `2 lss 10` is
  numeric, `"2" lss "10"` is a string compare (false). `a lss b` is true.
  `0x10 equ 16` is true. `if errorlevel 3` is true for 3, `4` false.
  `if 1==1 echo a else echo b` prints `a else echo b `. Parenthesised
  `(echo a) else (echo b)` works. `if cmdextversion 2` is true.
  `if %nopevar%==x` (undefined, empty) gives no output and no error.
  Errors (error level 1): `if` and `if 1==1` -> `The syntax of the command is
  incorrect.`; `if ==1 echo x` -> `echo was unexpected at this time.`.
  `if 1==1 echo a& echo b` prints `a` (no trailing blank) and `b `;
  `if 1==2 echo a& echo b` prints nothing: the `&` part belongs to the IF.
- FOR (at the command line echo is on): each iteration shows an empty line,
  then `PROMPT>command  ` (two trailing blanks after the expanded command),
  then the output. `a,b;c d` separates on comma, semicolon and blank. A
  pattern without matches and `()` print nothing. `for /l (1,1,0)` runs
  nothing. `for /d %i in (d\*)` lists directories only. `for /r d` gives full
  paths. `/f` options: `tokens=1,2 delims=,`, `tokens=*` (strips leading
  blanks, keeps the rest), default delims blank/tab, `delims=` with a
  quoted `'command'`, `skip=1`, `usebackq`, `eol=b` (a line starting with `b`
  is skipped; with `eol` set, `; comment line` is no longer a comment and
  yields token `;`; empty lines are always skipped), `tokens=2,3`,
  `tokens=1-3`. Without `eol`, `;` lines are skipped by default.
  Missing file: `The system cannot find the file nope.txt.`, error level 2.
  `%i` and `%I` are different variables (`%I` printed literally). Nested FOR
  shows the inner FOR line after substitution. `for %i in (a b)` and
  `... do` without command: `The syntax of the command is incorrect.`,
  level 1.
- COPY: `copy a b` prints `        1 file(s) copied.` and overwrites without
  asking, also with `echo y|` and `echo n|` piped in. A wildcard copy prints
  each source name (`w\f1.txt`) before the count. `copy a+b c` prints both
  names and `1 file(s) copied.`; the result ends with a Ctrl+Z (0x1A) byte.
- `md` of an existing directory: `A subdirectory or file d already exists.`
  with error level 0 here (inside `& `-chain, last command's level shown).
- `dir /b /s` lists directories without a trailing slash, full paths.
