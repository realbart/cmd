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

**Acceptance:** Test persistent sequential mutations, nested calls, scoping,
batch exit and session isolation against the selected reference. Explicitly
test the documented modern CMD behavior of `SETLOCAL` outside batch files.
