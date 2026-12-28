# Progress

## Current step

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
