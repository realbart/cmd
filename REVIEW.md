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

## Review of the current code, 2026-12-29

Static review of the first-party Rust code, tests, build and setup scripts,
including the uncommitted work. Vendored dependencies were not reviewed.
Unless marked otherwise, these findings are open and have not been reproduced
or fixed. Add bounded regression tests before fixing them. Windows behavior and
platform-specific fixes still need verification on their respective platforms.

### P1

1. **Windows reference runner can delete unrelated data — fixed, Windows unverified.**
   [`tests/reference/verify.cmd:7`](tests/reference/verify.cmd) reuses the
   fixed `%TEMP%\bat-reference` directory even when it already exists and
   recursively removes it at line 12. It can overwrite `output.txt` and delete
   everything else there. Use an exclusively created per-run directory and
   remove only that directory; test the pre-existing-directory case safely.
   Fixed with a bounded exclusive-create search and an isolated Wine regression;
   real Windows has not been tested.

2. **A failed directory scan can create a case collision — fixed.**
   [`src/lookup.rs:33`](src/lookup.rs) discards both `read_dir` errors and
   individual entry errors, treating an incomplete scan as proof that no
   matching name exists. In a searchable and writable but unreadable directory,
   an existing `Report` may be missed and redirecting to `report` can create
   a second file instead of reporting that uniqueness cannot be established.
   Scan errors now propagate; an unreadable-directory regression covers
   creation, lookup and the exact-name exception.

3. **An untranslatable PATH can enable the native current directory — fixed.**
   [`src/search_path.rs:59`](src/search_path.rs) returns an empty native PATH
   when all entries are omitted, including on invalid UTF-8;
   [`session.rs:149`](src/interpreter/session.rs) exports it. On Unix an empty
   PATH element denotes the current directory, so a native child can resolve
   a program there even though no supplied entry represented that directory.
   Do not replace failed translation with a search of a different directory;
   Native execution now fails explicitly if an explicitly set PATH has no
   representable entries; a child-lookup regression covers the case.

4. **Autonomous setup expects a handoff the agent is not asked to write — fixed.**
   [`AI-setup/setup.sh:362`](AI-setup/setup.sh) passes only `prompt.txt` to the
   agent but later requires `/run/bat-step/status` with `CONTINUE`, `STOP` or
   `BLOCKED` at line 381. The prompt does not describe that protocol. The
   mock in [`AI-setup/test-setup.sh:55`](AI-setup/test-setup.sh) writes it
   independently, so that test cannot catch the mismatch. A normal completed
   iteration therefore has no instructed way to continue. The separate setup
   task now passes the handoff contract to the agent; the mock runs the actual
   prompt assembly and verifies its contents. Real model behavior is untested.

### P2

5. **Long pipelines lose signal forwarding — fixed with a documented limit.**
   [`src/platform.rs:87`](src/platform.rs) has 64 child slots, while
   [`pipeline.rs:28`](src/interpreter/pipeline.rs) imposes no limit. Later
   children are silently untracked, so SIGTERM or SIGHUP can leave them
   running and the parent waiting for them. Bound the pipeline explicitly or
   track every child. Pipelines above the tracking capacity are now rejected
   before starting; the boundary and existing signal tests cover the change.

6. **PATH lookup can silently change non-UTF-8 values — fixed.**
   [`src/interpreter/programs.rs:28`](src/interpreter/programs.rs) uses
   `from_utf8_lossy` on a session-modified PATH. Invalid bytes become U+FFFD,
   potentially resolving a different real directory and program. The lookup
   now reports invalid UTF-8 rather than substituting it; a test checks an
   invalid entry against a real U+FFFD directory.

7. **Executable lookup tests mode bits instead of actual access — fixed.**
   [`src/platform.rs:42`](src/platform.rs) accepts any execute bit, and
   [`programs.rs:42`](src/interpreter/programs.rs) stops searching at that
   file. For example, an owned file with mode `0641` is not executable by its
   owner, but blocks a usable program later on PATH. The Unix lookup now checks
   effective execution access and the regression
   verifies that a later executable is found.

8. **Imported empty environment values disappear from the session — fixed.**
   [`src/interpreter/session.rs:48`](src/interpreter/session.rs) imports via
   [`Variables::set`](src/variables.rs), which removes empty values. A caller's
   `EMPTY=` is consequently undefined to `%EMPTY%` and `SET`, although the
   inherited native environment still contains it. Import now preserves
   empties while `SET name=` deletes them; the regression
   also verifies the native child environment.

9. **Help and version report success on output errors — fixed.**
   [`src/bin/bat.rs:66`](src/bin/bat.rs) ignores every `write_all` error,
   not only the documented broken-pipe case. A full or failing output device
   thus yields success without the requested output. The launcher now reports
   other errors; tests cover `/dev/full` and
   closed output pipes.

10. **Configuration can block before validation — fixed on Linux.**
    [`src/configuration.rs:38`](src/configuration.rs) opens the configured
    path before checking its type. If it names a FIFO without a writer, startup
    blocks in `File::open`; a non-regular stream can also block during reading.
    Linux pins the path without opening a device, checks its type and reopens
    the pinned regular file. FIFO, device and symlink regressions pass on Linux.
    Other Unix platforms retain nonblocking open and have not been verified.

11. **Mount roots containing `..` fail reverse translation — fixed.**
    [`src/mappings.rs:219`](src/mappings.rs) stores an accepted native root
    such as `/tmp/a/../b` without normalization, while `windows_path` uses
    lexical `strip_prefix`. A real `/tmp/b` path therefore does not match that
    mount, despite naming the same directory, and may be shown on a different
    drive or not shown at all. Parent-containing roots are resolved at session
    initialization, including symlinks; explicit and file mappings are tested.

12. **Wine comparison can pass despite a failed or timed-out run — fixed.**
    [`scripts/wine-reference.sh:36`](scripts/wine-reference.sh) compares a
    process substitution but does not check the substitution's exit status.
    If Wine prints the expected lines and then hangs or fails, `diff` can
    succeed and the script reports success. Capture and check the run status
    separately. Tests cover failure and timeout; an optional `.status` file
    records intentional exit statuses below the reserved runner-failure range.

13. **Deleting the generated command file is not repaired by a cached build — fixed.**
    [`build.rs:16`](build.rs) writes `dos/cmd.exe` outside `OUT_DIR`, but only
    source files are declared as rerun inputs. If the generated file is
    removed while Cargo's build is otherwise fresh, `cargo build` need not
    rerun the build script and `bat` cannot start. Cargo now tracks the file;
    an isolated regression verifies cached builds, deletion and modification.
