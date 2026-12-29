# Remove the daemon design

**Result:** One program, `bat`, that runs a command or an interactive shell
directly in the caller's terminal. Everything listed under "To remove" in
[history](../00-history.md) is gone; "To keep" still works.

The code is started again rather than cut down:

- `src/bin/bat.rs`: options, context, exit status; no other logic.
- an interpreter library with one entry: arguments and context in, exit status
  out. Until the parser exists it runs the command through `sh`.
- a platform module with all operating-system specific code, using the `libc`
  crate (sources vendored, so builds stay offline).

**Acceptance:** `bat -c`, `bat -k`, interactive `bat`, help and version work
with a terminal, with pipes and with files. Exit statuses are passed on,
including signals. No `batd`, `bat-session` or socket is created, no process
remains, and `scripts/test.sh` passes with bounded tests, including the real
`pwsh` terminal test.
