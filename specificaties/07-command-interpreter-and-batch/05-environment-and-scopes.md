# Environment and scopes

**Result:** Implement per-instance `SET`, `PATH`, `PROMPT`, errorlevel and
profile-specific environment scoping. Support modern `SETLOCAL`/`ENDLOCAL`
and delayed expansion where specified, distinguishing them from DOS 7.
Do not deep-copy state for every ordinary sequential command.

**Acceptance:** Test persistent sequential mutations, nested calls, scoping,
batch exit and session isolation against the selected reference. Explicitly
test the documented modern CMD behavior of `SETLOCAL` outside batch files.
