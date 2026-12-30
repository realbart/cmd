# Observed on Windows 11, round 2 (groups 5-15)

Recorded with `tests/windows/open-questions-2.cmd` on Windows 11
(10.0.26200.10251, cp437, en-US). Groups 1-4 (carets, operators, IF, FOR) are
in `10-windows-11-observations.md`. Every command ran as `cmd /d /c "..."`
with stdin from `nul`; the "error level" is the exit code of that `cmd /c`
(so the level of the last command). The fixture directory is the current
directory; `w\` and `d\` are sub directories of it.

## COPY, MOVE, REN, DEL, MD, RD

- `copy a b`: `        1 file(s) copied.` (8 blanks + count). Overwrites
  silently, also with `echo y|` / `echo n|`, and with `/y`.
- `copy w\f*.txt w\a`: prints each source name as given (`w\f1.txt`), then
  `        2 file(s) copied.`.
- `copy a+b c`: prints both names, `1 file(s) copied.`. The result file ends
  with a Ctrl+Z byte (0x1A) (`type` shows `one`, `two`, then the byte).
- `copy f w\a\b` where `b` is a directory: copies into it, `1 file(s)`.
- Errors: missing source `The system cannot find the file specified.`
  (level 1). Onto itself `The file cannot be copied onto itself.` then
  `        0 file(s) copied.` (level 1).
- `move file dir\` -> `        1 file(s) moved.`; `move dir newname` ->
  `        1 dir(s) moved.`; missing -> `The system cannot find the file
  specified.` (level 1).
- `ren w\f1.txt h1.txt` renames silently; `ren w\f2.txt w\h2.txt` (a path in
  the new name) -> `The syntax of the command is incorrect.` (level 1);
  `ren w\*.dat *.bak` works; missing -> `The system cannot find the file
  specified.` (level 1).
- `del file` is silent. `del dir` asks `<fullpath>\*, Are you sure (Y/N)? `
  (no line break, and with stdin empty nothing is deleted; level 0). `del
  missing` -> `Could Not Find <fullpath>`, level 0. The read-only test was
  invalid (the file had been renamed earlier): `del` printed `File not found
  - w\m3.dat` (from `attrib`) and `Could Not Find ...`; re-measure.
- `rd dir` with contents -> `The directory is not empty.`, level **145**.
  `rd` of an empty directory is silent. `rd /s /q` is silent. `md a\b\c`
  creates all levels, silent.
- `dir /b /s` prints full paths, without a trailing backslash, files and
  directories in one list sorted by name per directory.
- `md`, `rd`, `del`, `copy`, `type` and `ren w` without (enough) arguments:
  `The syntax of the command is incorrect.`, level 1.

## Other built-ins

- `path` -> `PATH=...`. After `set PATH=` or `path ;` it prints
  `PATH=(null)`; `path a;b` sets it.
- `prompt` (no argument) resets silently; `set prompt` shows the raw text
  (`PROMPT=$P$G`).
- `date /t` -> `Wed 12/30/2026 ` (trailing blank). `time /t` ->
  `02:41 PM`.
- `pushd d & cd & popd & cd` prints the `d` path, then the original. `pushd
  nope` -> `The system cannot find the path specified.` (level 1). `popd`
  with an empty stack: no output, level 1.
- `chcp` -> `Active code page: 437`.
- `cd` variants: `cd /d C:\`; `cd ..` above the root stays at `C:\`;
  `cd d ..` (unquoted blank) works (silent); `cd "d"` works;
  `cd d\sub\..` works; `c:` switches to the current directory of drive C;
  `chdir` equals `cd`.
- `echo abc| (set /p v=Prompt:& set v)` prints `Prompt: v=abc` (the prompt
  without line break, then the next output continues on the same line).
  `set /p v=Prompt:` with empty stdin prints `Prompt: ` and level 1.
- `echo y| choice /c yn /m Question` prints `Question [Y,N]?Y` and level 1.

## Which commands change the error level

Started with level 7. `[n]` is the level seen afterwards.

Reset to 0: `cd .`, `type nul`, `ver`, `vol`, `date /t`, `md`, `copy`
(success), `del`, `pushd .`, `call echo x`.
Keep 7: `set x=1`, `echo`, `if` (with a successful body), `title`, `path`,
`prompt`, `rd lvl1` (the directory did not exist after the earlier `md` ran
in its own `cmd`, so this was a failure that kept 7: not conclusive),
`set /a`, `setlocal`, `endlocal`, `popd` (empty stack), `shift`, `pause`,
`for`, `(echo a)`, `goto nowhere`, `rem`.
Set: `dir /b nope` -> `File Not Found`, level 1. `findstr x nul` -> 1.
Unknown command -> **9009**, also inside an `&` chain.
Spec 05's "cd resets to 0, echo and set keep it" holds.

## CALL :label inside a batch file (`cl.bat`)

- `%0` in the called label is `:sub`; `%1`, `%2` are the call arguments;
  `%~f0` is still the batch file path.
- `exit /b 3` in the routine returns to the caller with level 3.
- `call :nope` prints `The system cannot find the batch label specified -
  nope`, sets level 1 and the batch **continues** with the next line.
- `goto :eof` ends the routine. `call :sub2 "x y"` gives `%1` = `"x y"`,
  `%~1` = `x y`.
- Level at the end is the one of `exit /b 5`.

## Percent signs in a batch file (`pc.bat`, `@echo off`)

- `echo 100%` -> `100`; `echo 50%% done` -> `50% done`.
- `echo %` alone (a lone percent at the end) -> `ECHO is off.`: the percent
  disappears and `echo` is left.
- `echo %1x` with `arg` -> `argx`; `echo %%1` -> `%1`; `echo %nope:~1%` ->
  `~1`; `echo %~1` -> `arg`; `echo a%b` -> `ab` (an unterminated `%b` loses
  its percent); `echo %1 %2 %3` -> `arg  ` (two blanks).
- At the command line (not a batch) `echo %%` -> `%% ` and `echo %nope%` ->
  `%nope% ` (both kept as typed).

## Caret line continuation in a batch file (`cn.bat`)

- `echo a ^` + `b` -> `a b`. `echo c^` + `d` -> `cd`.
- `echo e & ^` + `echo f` -> `e ` and `f`.
- `(echo g^` + `h)` -> `gh`.
- `echo i ^` followed by an empty (here: single blank) line printed `i `,
  and the next line `echo j` was printed as text `echo j` (the following
  lines are swallowed into the continuation). Treat as unexplained; do not
  imitate before it is re-measured.

## Byte order mark

A UTF-8 BOM before `@echo off` is **not** skipped: the first line is
`<EF BB BF>@echo off`, which gives `'∩╗┐@echo' is not recognized ...` (the
BOM shown as cp437 `∩╗┐`), the batch continues with the next line. The first
line also gets echoed (echo was still on). Level 9009 when run via
`call bom.bat`, level 0 when started directly (the last command succeeded
in that case).

## `%0` and the PATH (`p4.bat` on the PATH, `spaced name.bat`)

- `p4` found through PATH: `%0` = `p4` (as typed), `%~f0` = full path where
  found, `%~dp0` = that directory with a trailing backslash. The same after
  `cd`, and via `call p4 x y`.
- `"p4"` (quoted) still runs `p4.bat` from the PATH, but `%0` = `"p4"` and
  `%~f0` = `<cwd>\p4` (not the found path).
- `"spaced name.bat" a b` -> `%0` = `"spaced name.bat"`, `%1`=`a`, `%2`=`b`.
- `spaced name.bat` and `spaced name` (unquoted) both found the file inside
  `cmd /c`, `%0` = `"spaced name.bat"`, no parameters. (This is the
  `cmd /c` rule for a command with blanks; not tested at the prompt.)

## Pipes

- `echo a | findstr z & echo [!errorlevel!]` -> `[1]`.
- `type nul | findstr a & echo [!errorlevel!]` -> `[1]`.
- `echo x | echo y` -> `y `.
- `(echo b& echo a) | findstr a` -> `a `.
- `echo a| (set /p v=Prompt:& set v)` -> `Prompt: v=a`.

## Bytes of output (hex)

- `echo.` -> `20 0D 0A` (a blank, then CRLF; the same blank appears in the
  `echo.` lines seen earlier).
- `echo` alone -> `ECHO is on.` + CRLF.
- `echo   a   b   ` -> `20 20 61 20 20 20 62 20 20 20 20 0D 0A`
  (the text after `echo ` unchanged, plus one extra blank before CRLF; here
  the quoted command had three trailing blanks).
- `echo a& echo b` -> `61 0D 0A 62 20 0D 0A`, that is `a`, CRLF, `b `,
  CRLF: the blank before `&` is gone, the blank at the end of the line stays.
- `ver` -> CRLF, `Microsoft Windows [Version 10.0.26200.10251]`, CRLF (an
  empty line first).
- `cd` -> path + CRLF. `set /a n=7/2` -> `3` with **no** line break.
  `echo hi > nul`, `type nul`, `title x` -> no bytes.

## SET details

- `set a.b=1` ok. `set =x` -> `The syntax of the command is incorrect.`
  (level 1). Names may start with a digit and contain blanks (`1x`, `a b`).
- `set a=  b  ` keeps leading and trailing blanks. `set a==b` -> value
  `=b`. `set a=b=c` -> value `b=c`.
- `set "a=b"c` is silent (text after the closing quote ignored).
- `set a` lists every variable whose name **starts with** `a` (so
  `ALLUSERSPROFILE`, `APPDATA`, ...), sorted by name.
- `set /a` (no expression): `Missing operand.`, level 1073750989.
  `set /a n=5.5` and `set /a n=1 2`: `Missing operator.`, level 1073750990.
- Results: `1+2` -> `3`; `n=1+2,m=n*2` -> `6` (last value; `set m` shows
  `m=6` right after it on the same line: `6m=6`); `n=5, n+=1, n` -> `6`;
  `1<<4` -> `16`; `(1+2)*3` -> `9`; `n=abc` -> `0`; `10-3-2` -> `5`;
  `2*3+4` -> `10`; `0xff` -> `255`; `n=-1` -> `-1`.
- A plain `set /a` result is printed without a line break.
