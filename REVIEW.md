# Code review: findings that still apply

The review of 2026-12-29 covered the daemon design, which was dropped the same
day (see [history](specifications/00-history.md)). Findings about the daemon,
protocol and relaying disappear with that code; the full list is in git. What
follows applies to the new code. None of it has been reproduced.

## Defects to avoid repeating

- Arguments, environment and paths need not be UTF-8: `std::env::args` and
  `std::env::vars` panic, and lossy conversion changes values. Use `OsString`.
- Never log command lines or environment values by default; they can hold
  secrets.
- Do not turn a failure into exit status 0.
- An error message names the source that was actually wrong.

## Portability

- Use the `libc` crate for declarations, structs and constants. Hand-written
  ones assumed Linux and glibc (`ptsname` returned `*const i8`, which should
  not compile on aarch64).
- `cfg(unix)` must not guard Linux-only code.

## Quality

- Use the standard library where it can: `IsTerminal`, `io::pipe`,
  `CommandExt::process_group`, `DirBuilderExt::mode`, `CARGO_PKG_VERSION`.
- No functions that do several things (the old `main` of `bat` was about 270
  lines) and no library that mixes unrelated subjects.
- Test helpers go in `tests/common/`; test files are split per subject.
- No test-only commands or helpers in product code.
