# Code review (2026-12-29)

Scope: `src/`, `tests/`, `scripts/`. Criteria: see the review task in
[PROGRESS.md](PROGRESS.md). Findings come from reading the code; the defects
have not been reproduced yet. `clippy` and `rustfmt` were not run.

## Common thread

1. Every step made the smallest fix inside the existing function, and no step
   revisited the structure. Result: very long functions and one mixed library.
2. There is no shared definition of what the three programs agree on: messages,
   names and limits are repeated as literals on both sides.
3. Platform details are typed by hand where they were needed, so Linux
   assumptions are spread over all files.
4. No formatter or linter guards any of this.

`AI-setup/prompt.txt` now has a "Code quality" section against this.

## A. Defects (fix first, each with a failing test)

- [ ] A1. `bat` hangs when arguments plus environment exceed
  `MAX_FRAME_SIZE` (1 MiB): `write_frame` refuses the INVOKE frame and the
  result is ignored (`src/bin/bat.rs`, `let _ = write_frame`). Other ignored
  send errors need the same check.
- [ ] A2. `bat` panics on an argument or environment variable that is not
  UTF-8 (`std::env::args`, `std::env::vars`). The working directory and
  everything `bat-session` parses is converted lossily. Pass `OsString` bytes.
- [ ] A3. `bat-session` always writes the full command line to `batd.log`
  (`SESSION_INVOKE`), also without `BAT_DEBUG`. Command lines can hold secrets.
- [ ] A4. `bat` exits with status 0 when `poll` fails (`break` out of the
  loop), and also when `EXIT_STATUS` cannot be parsed (`unwrap_or(0)`).
- [ ] A5. An invalid `--idle-timeout` value is reported as an invalid
  `BAT_IDLE_TIMEOUT_SECS`.

## B. Portability

- [ ] B1. `ptsname` returns `*const i8` instead of `c_char`: should not compile
  on aarch64.
- [ ] B2. `#[cfg(unix)]` guards values that are Linux-only (`SO_PEERCRED`,
  `TIOC*`, `O_*`, termios layout and flags, `SigAction`). On macOS this could
  compile and misbehave.
- [ ] B3. `src/bin/session.rs` declares `ioctl` with a `u64` request, wrong on
  32-bit targets; `src/lib.rs` declares it correctly.
- [ ] B4. Unix types and calls are used directly in all three programs and in
  unguarded parts of the library. Put them behind one platform module
  (terminal, process group, local socket, signals), so that Windows means
  adding an implementation.
- [ ] B5. `EIO` is tested as `raw_os_error() == Some(5)`.

## C. Reinvented wheels

- [ ] C1. Use the `libc` crate (approved by the user on 2026-12-29). It replaces
  all hand-written declarations, structs and constants (B1, B3, most of D) and
  offers `cfmakeraw` and `ptsname_r`. It adds no installed files. Vendor it for
  offline builds.
- [ ] C2. Without a new dependency the standard library already offers:
  `IsTerminal` (for `isatty`), `io::pipe` (for `pipe`),
  `CommandExt::process_group` (for `setpgid`), `DirBuilderExt::mode` (creates
  the runtime directory private at once, instead of `set_permissions` after).
- [ ] C3. `bat.rs` and `session.rs` redeclare functions that the library
  already exports (`poll`, `tcgetattr`, `kill`, `setsid`, `isatty`, ...).

## D. Magic numbers and strings

- [ ] D1. Protocol words: `INVOKE`, `EXIT_STATUS`, `ERROR`, `STDIN_ACK`,
  `STDIN_EOF`, `WINCH`, `STREAMS`, `SET_IDLE_TIMEOUT`, `IDLE_TIMEOUT_OK`,
  `SESSION_READY`, `BATD_READY`, `--await-first-client`. Replace by one
  `protocol` module with a `Message` enum that both encodes and decodes. The
  INVOKE encoder and decoder are now in different files, and it mixes
  little-endian counts with a big-endian frame length. Frame kinds become an
  enum.
- [ ] D2. Limits and times: 3600, 604800 (also repeated in messages and help),
  5 s, 2 s, 500 ms, 100 ms, 10 ms, 4096, 32 KiB, 16.
- [ ] D3. Signal numbers 1, 2, 3, 9, 13, 15; file descriptors 0, 1, 2; poll
  indexes 0, 1, 2.
- [ ] D4. Names: `batd`, `bat-session`, `batd.sock`, `batd.log`, environment
  variable names, and the version `"0.1.0"` (use `CARGO_PKG_VERSION`).

## E. Names

- [ ] E1. Abbreviations that hide meaning: `t1`, `sa`, `res`, `n`, `tmp`,
  `buf`, `msg`, `cmd`, `bin`, `g`, `e`, `d`, `l`.
- [ ] E2. Vague names: `start`, `attach`, `forward`, `send`, `Running`,
  `Completion`; `Output` shadows `std::process::Output`; `is_tty`, `terminal`
  and `stderr_tty` name the same idea in three ways.
- [ ] E3. `ucred`, `pollfd` do not follow Rust naming (acceptable only for raw
  FFI in one module).

## F. Size and responsibility

- [ ] F1. `bat.rs` `main` is about 270 lines: argument parsing, help, daemon
  startup, idle update, signals, invocation and the event loop.
- [ ] F2. `batd.rs`: `run` (~130 lines) mixes startup, idle policy and
  accepting; `handle_client` (~150 lines) mixes the idle request, session
  start and proxying.
- [ ] F3. `session.rs`: `main` holds the whole message dispatch.
- [ ] F4. `lib.rs` (600 lines) mixes configuration, FFI, terminal size, peer
  credentials, endpoint paths, framing and process supervision.

## G. Documentation and comments

- [ ] G1. Methods that need a purpose comment lack one, for example `run`,
  `handle_client`, `report_completion`, `cleanup_process_group`,
  `connect_to_daemon`, `TerminalModes`.
- [ ] G2. Inline comments that narrate the code ("Proxy Client -> Session",
  "Attempt 1", "Send initial size if TTY", "simple hack") disappear when those
  blocks become named methods.
- [ ] G3. Stale: the crate comment says client and server are not implemented.

## H. Unused and test-only code

- [ ] H1. `get_config_dir` is unused and contradicts the `~/.bat` decision.
- [ ] H2. `spawn_and_wait_for_ready`, `ProcessDiagnostics` and most of
  `PeerCredentials` serve only tests; `cleanup`, `diagnostics` and `readiness`
  tests therefore test a helper, not the product. Move or remove.
- [ ] H3. `GET_PID`, `SET_ENV`, `GET_ENV` are test probes in the production
  session.

## I. Tests

- [ ] I1. `RuntimeDir`, `OwnedProcess`, daemon startup and PTY helpers are
  copied between test files: move to `tests/common/mod.rs`.
- [ ] I2. `command_output.rs` (965 lines) and `idle_shutdown.rs` (714 lines)
  cover many subjects: split per subject.
- [ ] I3. `auth` and `endpoint` use fixed `/tmp` paths and `set_var` while
  tests run in parallel.
- [ ] I4. `test_frame_fragmented_read` does not fragment anything.

## J. Installed files

- [ ] J1. `bat-session` is a third program; only `bat`, `batd` and DOS command
  files may be installed. Make the session host a hidden mode of `batd`, which
  starts its own executable (`current_exe`). Tests that pass the
  `bat-session` path need a matching change, and so does
  `.idea/runConfigurations/bat_session.xml`.

## Proposed order

Each line is one step; all checks pass after each.

1. A1 to A5 and B1: behavior changes, test first.
2. Add `cargo fmt --check` and `clippy` to `scripts/test.sh` (formatting alone,
   no behavior change; check that both are available).
3. C1 and C2, B behind a platform module; tests unchanged.
4. D1 `protocol` module; tests unchanged.
5. J1: merge `bat-session` into `batd`.
6. F, E, G: split the programs; tests unchanged.
7. H, then I: change tests only, code unchanged.
