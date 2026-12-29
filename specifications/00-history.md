# 0. Current situation and how we got here

Written on 2026-12-29, when the daemon design was dropped. The requirements are
in [architecture](04-architecture.md). The cleanup described below was done on
2026-12-29; [PROGRESS.md](../PROGRESS.md) has the current situation.

## History

1. **C# version.** A client `bat` and a daemon `BatD` in .NET. The daemon
   existed to load the .NET runtime only once. It also aimed to run on Windows,
   which left Windows-style options in parts of the specifications.
2. **Rust version with a daemon.** The design was kept: a thin client `bat`, a
   per-user daemon `batd` and a session process per client. The terminal part
   was built and tested on Linux. Last commit with it:
   `6a79fef LAST VERSION WITH BATD`.
3. **Review.** A code review found long functions, a mixed library, hand-written
   Linux FFI and a stringly typed protocol.
4. **Daemon dropped (user decision).** The reasons for it no longer hold:
   - native code is shared between processes by the operating system, so a
     daemon saves no memory;
   - a session process existed anyway, so there is nothing to share a runtime
     with;
   - the only remaining task, shared state, fits in locked files;
   - without it, programs use the real terminal and nothing has to be relayed.

## Situation at the switch

```text
bat  <- socket ->  batd  <- pipes ->  bat-session  -> PTY/pipes ->  sh
```

`bat` forwards input, resizes and signals; `bat-session` forwards all output
back. The command language is that of `sh`; there is no interpreter and no
shared state yet. `scripts/test.sh` passed (59 tests).

## To remove

- `src/bin/batd.rs`, `src/bin/session.rs` and their `Cargo.toml` and
  `.idea/runConfigurations` entries.
- In `src/lib.rs`: framing protocol, endpoint and lock handling, idle timeout,
  peer credentials, PTY functions, process supervision, `get_config_dir`.
- In `src/bin/bat.rs`: daemon startup, `--idle-timeout`, relaying of input,
  output, resize and signals.
- `src/terminal_modes.rs`: it followed relayed output, which no longer exists.
- All tests of the daemon, protocol, idle timeout, endpoint, authentication,
  concurrency, readiness, cleanup and diagnostics.

## To keep

- Unix-style options, `-c`, `-k`, help and version of `bat`, and their tests.
- Exit statuses: 128 plus the signal number for a command ended by a signal.
- Terminal restoration after a command.
- The PTY test helpers and the real-`pwsh` terminal test, adapted to start
  `bat` directly.
- `scripts/test.sh` as the one command that runs all checks.

## Lessons for the new code

The findings of the review that still apply are in
[REVIEW.md](../REVIEW.md).
