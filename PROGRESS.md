# Progress

## Open bugs (next step: handle these first, in this order)

### BUG-1: regression runner fails since daemon logging was added

- Status: open, ready. This is the next step; the regression baseline is red.
- Also affects other idle tests: the leftover `batd.log` makes their temporary
  directory removal fail (`DirectoryNotEmpty`), which aborts the test binary.
- Reproduce: `bash scripts/test-focused.sh`.
- Actual: `startup_configuration_rejects_invalid_values` in
  `tests/idle_shutdown.rs` fails with "missing diagnostic" (empty stderr), then
  panics in `Drop` (`DirectoryNotEmpty`), which aborts the idle test binary.
- Cause: `setup_logging()` in `src/bin/batd.rs` redirects stderr to
  `<runtime_dir>/batd.log`, including startup configuration errors.
- Expected: invalid startup configuration is still reported on the caller's
  stderr, and the full runner passes.
- Related: a manually started `batd` without an argument looks up `bat-session`
  in `PATH`; if it is missing, "Failed to spawn session" is only explained in
  `batd.log`.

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
- Leftovers: `session.rs` still has the unused `SET_RAW_MODE` and
  `TOGGLE_RAW_*` hooks (they swallow input equal to those words);
  `tests/terminal.rs` still relies on them, is not in the runner and uses
  `pkill`.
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
