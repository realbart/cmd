# Progress

## Running all checks

`bash scripts/test.sh` runs the container tests, the host build and the
real-`pwsh` terminal test, with timeouts and a short summary.

## Open bugs (none open)

### BUG-3: terminal keeps mouse reporting on after `batd` is killed

- Status: done on Linux (2026-12-28); user confirmation in Konsole pending.
- Fix: `src/terminal_modes.rs` follows the forwarded output;
  `TerminalRestorer` in `bat` reverts modes still changed. Test
  `abrupt_end_reverts_terminal_emulator_modes` failed before the fix;
  `bash scripts/test.sh` passes after it.
- Reproduce: in a `bat` session with a program that enables mouse reporting,
  such as `tmux`, kill `batd`.
- Actual: the user is back in the outer shell (correct), but mouse clicks
  show up as escape codes.
- Expected: terminal modes enabled during the session are switched off.
- Likely cause (from the code, not verified): `TerminalRestorer` in
  `src/bin/bat.rs` restores only the termios settings. The program in the
  session never sends its disable sequences, so the terminal emulator stays in
  that mode. The same applies to any abrupt end of the program or session.
- Suggested fix: `bat` tracks the DEC private modes in the output it forwards
  and, on every exit path, reverts only those still changed: mouse reporting
  (9, 1000, 1002, 1003) and its encodings (1005, 1006, 1015), focus events
  (1004), bracketed paste (2004), alternate screen (47, 1047, 1049) and hidden
  cursor (25). Sequences may be split across frames. A blind reset could
  disturb modes the outer terminal had set.
- Acceptance: PTY test in `tests/command_output.rs`: a program in the session
  emits `ESC[?1000h ESC[?1006h`, the test kills its own `batd`, and the client
  output ends with the matching disable sequences; modes never enabled are not
  touched. Ask the user to confirm in Konsole.
- Specifications: `specifications/04-thin-client/03-restore-local-terminal.md`
  and `specifications/03-server-and-sessions/09-mouse-input.md`.

## Terminal part: finished

Agreed on 2026-12-28: finish these, one tested step at a time, before the next
major part (parser, then state). Checks run only through `scripts/test.sh`.
All five steps are done on Linux (2026-12-29).

1. BUG-3: restore terminal emulator modes. Done.
2. Redirected streams: done. A PTY is used only when stdin and stdout are both
   terminals, otherwise pipes; stderr stays separate when it is redirected;
   input is bounded by acknowledgements; end of file is forwarded; a broken
   output pipe ends `bat` with 141. Four new tests failed before the change.
3. Exit statuses: done. A command or `bat` ended by a signal gives 128 plus
   the signal number. The new test failed before the change.
4. `-c`, `-k` and help: done. `bat` has Unix-style options only; `/c`, `/k`
   and `/?` are left to the future `cmd` launcher. `-h`, `--help` and `-v` start
   no daemon.
5. Cleanup: done. The test hooks in `bat-session` and the `pkill` tests
   (`terminal.rs`, `invocation.rs`, `session.rs`, `startup.rs`) are removed;
   their useful coverage is in `tests/command_output.rs`, together with new
   checks for input pass-through, resize and Ctrl+C. The runner now also runs
   `auth`, `cleanup`, `diagnostics`, `endpoint` and `readiness`.

Final result: `bash scripts/test.sh` passes (59 tests, host build, real `pwsh`
terminal test).

Limitations: macOS, Windows and ARM are untested. Redirecting only one of
stdin and stdout gives pipes for both, so `echo x | bat less` has no terminal.
The command language is still that of `sh`.

Next major part: parsing and tokenizing of command lines, then session state.

Moved to the very end: `bat`'s own multiplexer for `START`
(`07-command-interpreter-and-batch/09-start-and-new-window.md`).

## Task: senior Rust code review

Status: in progress (requested on 2026-12-29), ahead of the parser.

Step 1: done. The findings are in [REVIEW.md](REVIEW.md) and
`AI-setup/prompt.txt` has a "Code quality" section (changed at the user's
request). No code changed; `bash scripts/test.sh` passed before and after.

Next action: the first item of "Proposed order" in `REVIEW.md` (defects A1 to
A5 and B1, one at a time, test first).

Decisions (user, 2026-12-29): the `libc` crate is approved, as is anything that
adds no installed files. Only `bat`, `batd` and command files that DOS also has
are installed, so `bat-session` must merge into `batd` (`REVIEW.md` J1).

Review all code and tests as a senior Rust developer:

- Portability: no shortcuts that make targeting another platform hard later.
  Known already: `ptsname` in `src/lib.rs` is declared with `i8` instead of
  `c_char`, which should not compile on aarch64 (from the code, not tried).
- Do not reinvent the wheel: find hand-written code that the standard library
  or a well-maintained crate already provides. The user wants as few external
  dependencies as possible; `libc` is approved, justify any other crate and let
  the user decide. Vendoring the sources (`cargo vendor`) keeps builds offline.
- No magic constants (inline numbers and strings).
- Method and variable names are clearly readable and follow Rust guidelines.
- The amount of inline documentation is right. Prefer method-level comments,
  especially where the name needs explanation; they state the higher goal the
  method serves, not what happens inside it. A need for inline comments means
  unclear variable names or a method that should be split.
- Code files are not too long; if they are, single responsibility is usually
  violated. A command implementation (`bat`, `dir`) describes all its
  parameters in one file, but delegates work to code that other methods can
  also call.

Order of work:

1. Collect the review comments in a file, as a task, before fixing anything.
2. If there are many, find the common thread and adjust `AI-setup/prompt.txt`
   so the problems do not come back.
3. Fix. Preferably refactor without changing tests; otherwise change either the
   tests or the code at a time, and get everything working in between.

## Open items

- Standing rule: every step that adds an option updates `bat --help`.
- To decide later: option style when `bat` itself runs on Windows. The specs
  that allow both styles probably come from the earlier multiplatform C#
  version. This includes `-c`/`-k` on the `cmd` launcher.

### BUG-1: regression runner fails since daemon logging was added

- Status: done on Linux (2026-12-28).
- Specification:
  `specifications/01-contracts-and-platform-scope/04-idle-timeout-configuration.md`.
- Changes: `batd` redirects stderr to `batd.log` only after a successful
  startup, and without an argument uses the `bat-session` next to itself.
  Tests remove `batd.log` during cleanup; two tests were added.
- Results: before the fix the existing test and both new tests failed for the
  expected reasons (20 other idle tests passed). After the fix
  `bash scripts/test.sh` passed: 1 daemon unit, 4 command-output, 23 idle,
  3 protocol, host build and the real-`pwsh` terminal test.
- Limitation: a `batd` started by `bat` that fails before it is ready (for
  example on bind) reports to a discarded stderr, not to the log.
- Not fixed: if the session cannot be spawned, `bat` exits without a message.

### BUG-2: `pwsh` hangs inside a `bat` session

- Status: done on Linux (2026-12-28); user confirmation with their own
  terminal pending.
- Changes: `src/bin/bat.rs` enters raw mode when stdin and stdout are both a
  TTY and restores on exit status, error, disconnect, SIGHUP, SIGINT, SIGQUIT
  and SIGTERM. It no longer acts on `RAW_MODE` frames and reads stdin without
  Rust's buffer. `tests/command_output.rs` covers this without
  `TOGGLE_RAW_ON`. `scripts/test-focused.sh` passes extra arguments to cargo.
- Results:
  - Before the fix the new test failed: "client did not enable raw mode".
  - `bash scripts/test-focused.sh -- --skip
    startup_configuration_rejects_invalid_values`: daemon unit, command-output
    (4) and protocol (3) pass; idle tests still fail because of BUG-1.
  - On a temporary copy with only `setup_logging()` disabled, the full runner
    passed: 1 + 4 + 21 + 3.
  - `python3 scripts/test-pwsh-terminal.py` passed, including
    `bat` > `bash` > `pwsh`.
- Not tested: macOS, Windows, interactive full-screen programs, large pastes.
- Leftovers (removed on 2026-12-29): the `SET_RAW_MODE` and `TOGGLE_RAW_*`
  hooks in `session.rs` and `tests/terminal.rs`.
- Specifications:
  `specifications/03-server-and-sessions/07-terminal-input-and-output.md`,
  `specifications/03-server-and-sessions/08-terminal-mode-changes.md` and
  `specifications/04-thin-client/03-restore-local-terminal.md`.
- Reproduce (reported by the user on Linux): run `./bat`, then `bash`, then
  `pwsh` (PowerShell 7.6.6).
- Actual: the banner appears, then `^[[27;1R` is shown and the session hangs.
  Entered command lines are also shown twice.
- Expected: `pwsh` reaches its prompt and accepts input, without double echo.
- Verified on 2026-12-28 with real `pwsh`
  (`cargo build && python3 scripts/test-pwsh-terminal.py`, runs on the host,
  not in the container runner):
  - `pwsh` directly: PASS.
  - `bat pwsh`: FAIL, outer terminal stays canonical with echo, the cursor
    reply is echoed and the prompt takes about 11 s (.NET's first-query
    timeout is 10 s).
  - `stty raw -echo` before `bat pwsh`: PASS. So the missing client raw mode
    explains the failure; no parent-process handling is needed.
  - Sources: .NET `ConsolePal.Unix.cs` (`TryGetCursorPosition`) and
    `pal_console.c` configure only their own (inner) terminal. No startup
    parent-process detection was found in PowerShell's host sources.
  - Done means this script exits 0, in addition to the acceptance below.
- Cause: the client only enters raw mode on a
  `RAW_MODE ON` frame, which `bat-session` sends only for `SET_RAW_MODE` or the
  `TOGGLE_RAW_ON` test input. A normal session therefore stays in cooked mode:
  the reply to `pwsh`'s cursor position query (`ESC[6n`) has no newline, so it
  is echoed and held in the line buffer.
- Likely also affected (not verified): arrow keys, tab completion, Ctrl+C
  (ends the client instead of reaching the program) and full-screen programs.
- Acceptance: extend the PTY test in `tests/command_output.rs` (no `pwsh`
  needed). Without sending `TOGGLE_RAW_ON`, a program in the session emits
  `ESC[6n`, the test replies `ESC[27;1R` without a newline and the program
  receives it; input is echoed once; the terminal settings are restored on
  exit. The current test sends `TOGGLE_RAW_ON` itself and so hides this bug.
  Non-TTY behaviour stays unchanged. Ask the user to confirm with real `pwsh`.

## Current step

- Step: Concurrent client startups
- Status: done on Linux (2026-12-28).
- Specification:
  `specifications/04-thin-client/02-concurrent-client-startup.md`.
- Changes: `batd` takes an exclusive lock on `batd.lock` in the runtime
  directory for its whole life; only the holder may replace or remove the
  socket. Another daemon exits successfully when the endpoint accepts a
  connection, and fails after 5s if the lock is held but it never does.
  `tests/concurrent.rs` replaced its `pkill`-based test and is now in
  `scripts/test-focused.sh`. Other tests remove `batd.lock`.
- Tests: `bash scripts/test.sh` passed before the change. The new daemon race
  test then failed in round 0 (a daemon panicked while binding after removing
  the stale socket); the client recovery test already passed. After the fix
  all checks pass: 1 + 8 + 2 + 23 + 3, host build and the `pwsh` test.
- Limitations: needs Rust 1.89 or newer (`File::try_lock`); macOS and Windows
  untested.
- Observed for `03-server-and-sessions/12-per-user-singleton.md`, not fixed:
  an existing runtime directory is used without checking its owner or mode
  (the `/tmp/bat-run-<uid>` fallback could be created by another user), and a
  different `XDG_RUNTIME_DIR` yields a second daemon for the same user.
- Next action: that per-user singleton specification. On 2026-12-28 the user
  decided that the shared daemon lives in `~/.bat/run/<host-name>/` (home from
  the account database) and that accounts without a usable home get a private
  daemon per outermost invocation. The specifications were updated; the code
  still uses `BAT_RUNTIME_DIR`, `XDG_RUNTIME_DIR` or `/tmp`. Implement the
  shared rendezvous and the private daemon as separate steps. A new
  `01-contracts-and-platform-scope/05-configuration-file.md` specifies
  `config.ini` (`~/.bat/config.ini`), mount points, exclusions and startup
  scripts; nothing of it is
  implemented.

## Recorded step: termination and errors

- Step: Termination and errors
- Status: done (2026-12-28)
- Specification:
  `specifications/03-server-and-sessions/11-termination-and-errors.md`, with
  the outcomes from
  `specifications/01-contracts-and-platform-scope/02-prompt-and-process-lifecycle.md`.
- Scope: session spawn failure, session-process exit, daemon exit and client
  disconnect. Liveness probes and `--shutdown` remain out of scope.
- Changes: `bat` reports "the connection to the session was lost" and exits 1
  when the connection closes without `EXIT_STATUS`/`ERROR`, after restoring
  the terminal (was: silent exit 0). `batd` sends `ERROR Failed to start
  session: ...` when the session cannot start (was: silent close).
- Tests: `bash scripts/test.sh` passed before the change; the new cases in
  `tests/command_output.rs` and the updated log case in
  `tests/idle_shutdown.rs` failed as expected; all checks pass after it.
  Client-disconnect cleanup already worked and now has a regression case.
- Not covered: `bat` stopped by SIGHUP/SIGINT/SIGQUIT/SIGTERM still exits 0;
  cleanup of background jobs of an interactive shell on disconnect is not
  verified; macOS and Windows untested (cleanup tests read `/proc`).

## Previous recorded step

- Step: Resume runtime daemon idle timeout updates
- Status: done (runtime timeout scope on Linux)
- Specifications: `specifications/01-contracts-and-platform-scope/04-idle-timeout-configuration.md`
  and `specifications/05-integration-idle-timeout-and-acceptance/04-shutdown-race-and-multiple-clients.md`.
- Scope: resume the incomplete runtime timeout step and its client/control
  accounting; explicit shutdown and liveness probes remain out of scope.
- Planned regression and acceptance checks: `bash scripts/test-focused.sh`,
  including a new focused regression showing that an invalid control request
  does not restart an otherwise idle daemon's deadline. Retain the existing
  zero-timeout, multiple-client, concurrency and interactive-shell regressions.
- Changes: distinguish pending connections, control requests and session
  leases. A pending connection prevents premature shutdown while its purpose is
  identified; a rejected or completed control request does not restart the idle
  deadline. A real session's last disconnect starts that deadline even if a
  control request is still pending. A session timeout update and registration
  remain atomic. Documented the Unix idle-control frames in
  `specifications/03-server-and-sessions/02-protocol-and-messages.md`.
- Checks and evidence:
  - Baseline `bash scripts/test-focused.sh` passed: 1 daemon unit, 4
    command-output, 15 idle and 3 protocol tests.
  - Before the fix, `bash scripts/test-focused.sh` failed the new rejected
    control-request test because the daemon restarted the idle deadline.
    After adding a pending-control test, the same runner failed both tests for
    the expected accounting defects.
  - The first implementation attempt passed both new tests and the existing
    regressions. Further recorded tests cover a zero-timeout command starting
    a daemon, ordering of connected updates, and standalone and command
    updates near the idle deadline.
  - Final `bash scripts/test-focused.sh` passed: 1 daemon unit, 4
    command-output, 21 idle and 3 protocol tests. The runner uses an isolated
    offline Podman container and a 120-second deadline. Existing compiler
    warnings remain.
- Limitations: tests sample deadline races and do not exhaust all schedules;
  cross-user rejection, Windows, macOS and PowerShell were not tested. Forced
  shutdown, dead-client liveness and general reconnect/startup races remain
  separate work and are not claimed complete.
- Next action: select the next ready, independently testable lifecycle
  specification after reviewing its dependencies and actual implementation.
- Platform: Linux in the existing Podman image; Windows and macOS unavailable.

## Previous recorded step

- Step: Apply runtime daemon idle timeout updates
- Status: blocked (partial implementation; acceptance and client accounting incomplete)
- Specification: `specifications/01-contracts-and-platform-scope/04-idle-timeout-configuration.md`
  and `specifications/05-integration-idle-timeout-and-acceptance/04-shutdown-race-and-multiple-clients.md`.
- Scope: standalone and accompanying runtime timeout updates only; no explicit
  shutdown or per-client liveness work.
- Dependencies: existing daemon endpoint, client protocol and startup idle timer.
- Changes: the client recognizes a leading `--idle-timeout SECONDS`, validates
  it before connecting, and sends a control request to the authenticated
  daemon. A standalone request does not start a daemon; a request with a
  command reserves the connection while applying the shared setting. The
  daemon stores the timeout under its idle-state mutex. Added regression tests
  for standalone updates, an absent daemon, invalid input, idle timer restart,
  concurrent updates, zero with a command and existing clients, a client that
  has not sent a frame, and preserving command arguments.
- Checks and evidence:
  - Before implementation,
    `timeout --kill-after=5s 120s cargo test --locked --offline --test idle_shutdown`
    passed all 7 existing tests.
  - Before implementation,
    `timeout --kill-after=5s 30s cargo test --locked --offline --test idle_shutdown standalone_idle_timeout_update`
    timed out (exit 124): the previous client treated the new option as a
    session invocation.
  - The first implementation attempt did not compile; the next attempt passed
    the two standalone tests, but introduced regressions for a connected client
    without a first frame and for command arguments. `bash scripts/test-focused.sh`
    exposed both. The third implementation attempt fixed those regressions.
  - After adding a test with an incorrect shell exit-code assumption,
    `bash scripts/test-focused.sh` failed that test; its assertion was changed
    to verify argument forwarding without assuming the shell's error code.
  - Final `bash scripts/test-focused.sh` passed: 1 daemon unit test, 4
    command-output tests, 15 idle tests and 3 protocol tests. The script runs
    offline inside the existing isolated container with a 120-second timeout;
    existing compiler warnings remain.
  - A host `timeout --kill-after=5s 120s cargo test --locked --offline --test idle_shutdown`
    was interrupted; it is not counted as a pass.
- Blockers and next action: accepted control connections currently use the
  same `ClientLease` as sessions, so control-only connections count as clients
  and their final disconnect can restart the idle period even without a
  successful update. Separate pending/control accounting from actual sessions
  without losing atomic shutdown protection. Add deterministic acceptance
  tests for updates racing the idle deadline, update ordering under concurrency,
  and starting a new daemon with a zero-timeout command. Verify bounded explicit
  errors rather than orphaned connections when shutdown wins the race. Resume
  this same step in a fresh iteration; do not treat the passing focused suite as
  proof of the complete specification.
- Platform: Linux in the existing Podman image; Windows and macOS untested.

## Previous completed step

- Step: Configure and apply daemon idle shutdown at startup
- Status: done (bounded disconnect cleanup)
- Specifications: `specifications/01-contracts-and-platform-scope/04-idle-timeout-configuration.md`
  and `specifications/05-integration-idle-timeout-and-acceptance/02-idle-shutdown.md`.
- Scope: startup environment setting and the client-free idle timer only;
  runtime timeout changes, liveness probes and forced shutdown remain future work.
- Dependencies: daemon endpoint, client/session handling and monotonic time.
- Planned changes: make session input EOF interrupt a running `-c` command,
  terminate only the owned PTY shell process group with a bounded SIGTERM/
  SIGKILL fallback, preserve normal command completion and status reporting,
  and let the client handler lease end promptly. This resumes the existing
  partial implementation; it does not add runtime timeout updates or forced
  shutdown.
- Changes: the session now keeps reading stdin while a `-c` command is active
  instead of waiting synchronously in the main session loop. It records the
  owned PTY shell process group and, on stdin EOF or session input failure,
  sends SIGTERM to that process group, waits up to 500 ms, then sends SIGKILL
  if it remains. Normal command completion still reports `EXIT_STATUS` from
  the completion thread before the session exits.
- Checks:
  - `timeout --kill-after=5s 20s cargo test --locked --offline --test idle_shutdown idle_shutdown_after_client_disconnects_during_command`
    passed; `idle_shutdown_after_client_disconnects_during_command` completed
    successfully in 1.02 seconds.
  - `timeout --kill-after=5s 120s bash scripts/test-focused.sh` passed:
    1 daemon unit test, 7 idle integration tests, 4 command-output integration
    tests and 3 protocol integration tests.
- Result: done for the blocked disconnect/lifecycle defect; this step has now
  bounded cleanup of the owned running PTY command. It does not prove process
  ownership beyond the focused Linux acceptance, does not implement runtime
  timeout updates or liveness probes, and does not implement forced shutdown.
- Platform: Linux only; Windows and macOS are unavailable.
- Next action: select the next independent ready specification step. The
  remaining idle work is runtime timeout updates, liveness probes and forced
  shutdown; these require separate testable steps. Do not claim them complete.
- Platform: Linux; Windows and macOS are unavailable.
- Handoff: `/run/bat-step` is not mounted in this manual session.

## Previous completed step

- Step: Complete an interactive shell session after shell exit
- Status: done (limited scope below)
- Specification: `specifications/03-server-and-sessions/10-interactive-shells.md`
  and `specifications/04-thin-client/03-restore-local-terminal.md`
- Dependencies: existing client, daemon, session process and PTY support.
- Changes: the no-argument interactive session waits for the shell and its
  terminal output, reports the exit status, and ends the session. Lifecycle
  specifications now distinguish failed-client cleanup, configurable daemon
  idleness, soft zero-timeout shutdown and forced shutdown.
- Evidence: before the fix, the PTY regression timed out waiting for the
  client to exit. Afterward the real client, daemon and session executed
  Bash, returned its final output and exit status 7, and restored a terminal
  whose raw mode was deliberately toggled during the test.
- Checks: `bash scripts/test-focused.sh` passed four command-output tests
  and three protocol tests in a networkless Linux container. The tests use
  their own operation deadlines; the script adds container/process deadlines.
  `timeout --kill-after=5s 120s cargo build --locked --offline --bins` passed
  on the host. Builds emitted existing warnings. Existing tests using
  process-name-based `pkill` were not run on the host.
- Limitations: this step covers the no-argument interactive invocation, not
  `-k` or other shell invocation forms. The test deliberately enables raw
  mode through the existing test control path; it does not establish all
  terminal-mode or failure-restoration behavior. Output drain can still wait
  on a descendant retaining the PTY or a non-consuming client. Neither
  lifecycle timer nor either shutdown flag is implemented yet.
- Next action: implement and test the separately specified daemon idle
  configuration and lifecycle in small independently verifiable steps.
- Platform: Linux/Bash; PowerShell, Windows and macOS were not tested.
- Handoff: `/run/bat-step` is not mounted in this manual session.

## Previous completed step

- Step: Preserve short-command output before reporting `-c` completion
- Status: done (limited scope below)
- Specification: `specifications/04-thin-client/04-invocation-and-streams.md`
  and `specifications/03-server-and-sessions/07-terminal-input-and-output.md`
- Scope: correct and test the observed missing output from a short `-c` command;
  this does not complete the entire redirected-streams specification.
- Existing evidence: an isolated Linux run of `bat -c 'printf BAT_CHECK_OK'`
  returned exit code 0 with empty stdout. An interactive shell also remained
  open after `exit`; that separate lifecycle defect is not part of this step.
- Changes: the session waits for terminal output to reach EOF before sending
  the command's exit status. Terminal read/forward failures are reported to
  the client, which prints the error and exits nonzero. The client restores
  its terminal before exiting on a status or error.
- Evidence: before the fix, the new delayed-output regression lost `suffix`.
  The passing tests cover short output repeated ten times, 1 MiB of binary
  output and exit codes, delayed output from a child retaining the terminal,
  actual client-to-daemon-to-session short and 1 MiB output, and a simulated
  session error reported by the client.
- Checks: the following isolated, networkless Linux run passed all three
  `command_output` tests, all three `protocol` tests, and the offline binary
  build (with existing compiler warnings):
  ```sh
  timeout --kill-after=5s 120s podman run --rm --network none --userns=keep-id --user "$(id -u):$(id -g)" --cap-drop=ALL --security-opt=no-new-privileges --tmpfs /tmp:rw,nosuid,nodev,size=2g -e HOME=/tmp/home -e CARGO_HOME=/tmp/cargo -e CARGO_TARGET_DIR=/tmp/target -v "$PWD:/workspace:ro" --workdir /workspace --entrypoint sh localhost/bat-ai-agent:1 -c 'mkdir -p "$HOME" "$CARGO_HOME"; cargo test --locked --offline --test command_output --test protocol && cargo build --locked --offline --bins'
  ```
  `timeout --kill-after=5s 120s cargo build --locked --offline --bins` also
  passed on the host and refreshed `target/debug` (with existing warnings).
  Existing tests using process-name-based `pkill` were not run on the host.
- Limitations: a descendant that keeps the PTY open can delay completion
  indefinitely; a client that stops consuming output can also block forwarding.
  Client liveness and bounded cleanup need a separate lifecycle step. This does
  not establish separate stderr/stdout, stdin, argument handling, or interactive
  shell completion and terminal restoration across all exit paths.
- Next action: investigate and fix the separately observed interactive shell
  remaining open after `exit`, with an end-to-end terminal-restoration test.
- Platform: Linux; Windows and macOS are not available in this session.
- Handoff: `/run/bat-step` is not mounted in this manual session.

## Previous recorded step

- Step: Session isolation
- Status: done
- Specification: `specifications/03-server-and-sessions/05-session-isolation.md`
- Dependencies: Rust and Cargo; standard library.
- Changes:
  - Implemented proxying in `batd` to connect client sockets to session-host pipes using protocol framing.
  - Verified that concurrent sessions have independent environment states and do not leak between them.
  - Provided `get_endpoint_path_in` and `ensure_dir_isolated` primitives for path-based isolation.
- Platform: Linux.
- Checks:
  - `timeout --kill-after=5s 120s cargo test --locked --offline` — passed (14 integration tests total).
    - `test_session_isolation`: verified independent environment variables across sessions.
- Next action: Move to Major Step 5 "Session-host handover".
- Handoff: `/run/bat-step` is not mounted, so no runner status file could be written.

## History

- Initially no product implementation steps had been recorded. Existing
  specifications and AI setup were project preparation, not proof of
  implemented product behavior.
- Rust project foundation: done.
- Process and readiness: done.
- Timeouts and cleanup: done.
- Failure diagnostics: done.
- Local endpoint, protocol and access control: done.
- Session process: done.
- Session isolation: done.
- PTY and terminal: done. Implemented terminal dimensions (WINCH), raw mode, and interactive shell support with full-duplex proxying. Verified with PTY-based integration tests.
- Thin client: done. Implemented automatic daemon startup, context forwarding (CWD, argv, environment), terminal restoration, and exit code forwarding. Verified with concurrent and complex invocation tests.
- Robust test cleanup: done. Integrated `pkill`-based `CleanupGuard` into the test suite to ensure no orphaned processes remain after tests.
- Debugging support: done. Added `BAT_DEBUG` environment variable to enable verbose logging of protocol frames and process lifecycle across `bat`, `batd`, and `bat-session`.

The earlier "PTY and terminal" and "Thin client" completion claims require
revalidation: the isolated failures recorded above contradict those claims.
The `pkill`-based cleanup can terminate unrelated processes and is not safe
for this shared environment.

## Lifecycle requirements to address later

- Detect an unresponsive client separately from an idle user; after retries,
  clean up only that client's server session.
- When no clients remain, stop the daemon after a configurable idle period.
  The startup setting and normal idle path are implemented within the
  limitations recorded above, including the disconnect cleanup fix. The
  specified default is one hour; runtime timeout updates are implemented for
  the Linux scope and limitations recorded in the current step.
- Implement the separately specified forced shutdown flag, notifying
  connected clients and ending their sessions. These lifecycle behaviors
  are specified, not yet implemented.
