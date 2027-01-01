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

## Current evidence

- 2027-01-01: `Cargo.toml` declares only `bat`; the tracked binaries contain
  only `src/bin/bat.rs`, and a search of source, scripts and tests found no
  daemon implementation. This is inspection, not full acceptance.
- Early interactive-shell evidence check, **completed with limitations**:
  `TMPDIR="$PWD/target" timeout --kill-after=5s 200s python3 -B scripts/test-pwsh-terminal.py`
  passed on Linux: direct pwsh, bat → pwsh, bat → bash → pwsh, and the
  diagnostic raw-terminal case. The nested case sends a PowerShell command,
  observes its output, and exits. This used the existing `target/debug/bat`;
  no files under `src` or `commands`, nor Cargo manifests or build scripts,
  were newer than that executable. It was not rebuilt in this check. The
  script does not assert terminal restoration, and does not send a command
  directly to bash. Native Windows and macOS remain untested. No code was
  changed.
- The normal Rust regression entry point `scripts/test-focused.sh` writes to
  `/tmp` inside its container, which the test agent reported its session
  forbade. A later session successfully used the bounded runner; see
  [workflow task 2.7.2](../02-test-harness-and-platform-foundation/07-unattended-agent-workflow-tasks.md).
  This does not resolve that agent-session restriction or establish full
  daemon-removal acceptance.

## 3.1.1 Interactive shell acceptance

**Status:** done on Linux; no implementation attempt. The test
container has now passed a current-session baseline, so the earlier agent's
session-specific scratch restriction does not prevent this check here.

- A real-PTY regression starts bash through the actual interactive
  `bat`, sends a command, observes its output, exits both shells and compares
  terminal settings with the original settings. It passed without a code fix;
  [test findings](01-remove-daemon-test-findings.md) contain commands and
  results.
- This is one Linux acceptance check, not completion of daemon-removal
  acceptance or proof for Windows/macOS.

## 3.1.2 Remaining daemon-removal acceptance

**Status:** blocked on an invocation-suite failure. The bounded isolated
invocation run had 180 passing tests and one failing DIR assertion; see the
[test findings](01-remove-daemon-test-findings.md). No implementation change
was made. The full aggregate `scripts/test.sh` was not run and must not be
reported as passed.

### 3.1.2.1 Diagnose the failing DIR assertion

**Status:** diagnosed on Linux; no implementation attempt. First reproduce the
single existing failure with `bash scripts/test-focused.sh --test invocation
dir_s_renders_detailed_sections_for_each_directory`. In a disposable copy of
the current tracked files, add failure-only stdout/stderr diagnostics to
that same assertion without changing its condition; repeat the same bounded
script there. Record the observed paths separately in the DIR findings and
leave the project test and command implementation unchanged. The diagnostic
does not authorize a fixture or product fix without the protected workflow
gate. Native Windows and macOS are outside this Linux investigation.
Baseline: the targeted script reproduced the existing failure at
`output.stdout.contains(root)` (0 passed, 1 failed, 180 filtered out).
In the disposable copy, the same test and condition failed again; its diagnostic
showed the actual container fixture path rather than the hard-coded host path.
Details and the blocked fix are recorded in the DIR findings. The project test
SHA-256 remained `4bdac789800fe8a443ff4984a89dbf3cd7239bf81dcf9587ae967d406a8f7294`;
the diagnostic-only copy was
`fe1f34e12eea30e14be2cbd9f0e0b194d8e5e153fbe94f9aaa21b11306b6b212`.
No native Windows/macOS or aggregate-suite acceptance was established.
