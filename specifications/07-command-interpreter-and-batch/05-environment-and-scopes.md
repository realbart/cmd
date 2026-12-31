# Environment and scopes

**Result:** Implement per-instance `SET`, `PATH`, `PROMPT`, errorlevel and
profile-specific environment scoping. Support modern `SETLOCAL`/`ENDLOCAL`
and delayed expansion where specified, distinguishing them from DOS 7.
Do not deep-copy state for every ordinary sequential command.

Inside a batch file, `SETLOCAL` saves the variables, the current directory
and the delayed expansion state; `ENDLOCAL` restores them, and a batch file
that ends or leaves with `EXIT /B` restores what its own unmatched `SETLOCAL`
commands saved. An `ENDLOCAL` without a `SETLOCAL` of the same batch file does
nothing, and a called batch file never ends the scope of its caller.
`ENABLEDELAYEDEXPANSION` and `DISABLEDELAYEDEXPANSION` apply until that scope
ends. Outside batch files both commands have no effect. The error level and
`%CD%` are not part of what is restored. Only the directory of the current
drive is restored.

`%ERRORLEVEL%` expands to the numeric status of the last command, including
normal substring modifiers. Successful `ECHO` and `SET` preserve that value;
successful `CD` resets it to 0. `&&` and `||` follow command success rather than
the numeric value; a fallback entered through `||` sets it to 1. Each pipeline
part starts with an error level of 0.

Windows 11 measurements (started with level 7, spec 07/11) show which commands
keep the level and which reset it to 0:

- Keep it: `set`, `set /a`, `echo`, `if`, `for`, `(group)`, `title`, `path`,
  `prompt`, `setlocal`, `endlocal`, `popd` with an empty stack, `shift`, `pause`,
  `rem`, `goto`.
- Set it to 0: `cd`, `md`, `type nul`, `ver`, `vol`, `date /t`, `copy`, `del`,
  `pushd`, `call echo x`.
- Set it to a non-zero value: `dir` on a missing file (1), `findstr` without a
  match (1), an unknown command (9009), `rd` of a non-empty directory (145).
- At the prompt a missing command leaves 9009; as the exit code of `cmd /c`
  that becomes 1.
- A variable called `errorlevel` overrides the real level (`set errorlevel=0`)
  until it is removed with `set errorlevel=`.
- `set /a` errors use large levels: `Missing operand.` gives 1073750989,
  `Missing operator.` gives 1073750990, `Divide by zero error.` gives
  1073750993.

**Acceptance:** Test persistent sequential mutations, nested calls, scoping,
batch exit and session isolation against the selected reference. Explicitly
test the documented modern CMD behavior of `SETLOCAL` outside batch files.

## Still open for implemented scope commands

- Add consolidated `SET`, `SETLOCAL`, `ENDLOCAL`, `CD` and drive-switch help
  entries derived from the behavior above and register their `/?` routes.
- Implement and specify `SET /A` and `SET /P`; they are currently explicit
  unsupported forms.
- Resolve exact unknown-option handling for `SETLOCAL`.
- Test every drive's remembered directory and clarify that only the current
  drive's directory is restored by a scope.

## Observed on Windows 11 (10.0.26200.10251)

Run with `tests/windows/open-questions.cmd` on a real cmd.exe.

- `SETLOCAL` with an unknown argument inside a batch file prints
  `Invalid parameter to SETLOCAL command` and sets the error level to 1. Run as
  `cmd /c` outside a batch file it is accepted silently (wine accepted it
  everywhere).

  ```
  @echo off
  setlocal bogus
  if errorlevel 1 (echo failed) else echo accepted
  ```
  Output: `Invalid parameter to SETLOCAL command`, `failed`.
  `cmd /c "setlocal bogus & if errorlevel 1 (echo failed) else echo accepted"`
  prints `accepted`.
