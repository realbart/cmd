# Progress

## Current situation (2026-12-29)

The daemon design is dropped. The specifications describe the new design; the
code still is the old one. Read [history](specifications/00-history.md) first.
The last daemon version is commit `6a79fef`, which also holds the earlier
progress notes.

No code has changed since. `bash scripts/test.sh` runs all checks (container
tests, host build, real-`pwsh` terminal test) and passed for the old code.

## Next action

[Remove the daemon design](specifications/03-launcher-and-processes/01-remove-daemon.md),
in small tested steps:

1. Add the vendored `libc` crate and the platform module. Check that the
   offline container build finds it. `libc` 0.2.178 is in the host's cargo
   cache, so vendoring on the host should work without network access
   (not tried yet).
2. New `bat` that runs `sh` directly on the caller's terminal or streams, with
   the existing options. Write its tests first, reusing the PTY helpers.
3. Delete `batd`, `bat-session`, the old library code and their tests; adapt
   `scripts/`, `Cargo.toml` and `.idea/runConfigurations`.

After that:

1. A recognizable `cmd.exe` as build output, and the search for it at start
   (`09-memory-packaging-and-compatibility/07-installation-layout.md`,
   "Finding the DOS directory"). Design the marker and method with a view to
   the later module interface.
2. Parsing and tokenizing of command lines, then session state.

## Decisions (user)

- No daemon. Only `bat` and command files that DOS also has are installed.
- `bat` searches its own directory and all below it for `cmd.exe`, adds that
  directory to the front of the virtual `PATH`, and does not run without a
  recognizable `cmd.exe`
  (`09-memory-packaging-and-compatibility/07-installation-layout.md`).
- The `libc` crate is approved, as is anything that adds no installed files.
- `bat` takes Unix-style options only; inside it, Windows behavior leads.
- The interpreter and internal commands are in `bat`. External commands have
  their code in their own file with an `execute` entry; general parsing is a
  service of `bat`. `cmd.exe` only parses its parameters and lets `bat` start
  itself again (`08-command-catalogue-and-utilities/11-native-prefixed-modules.md`).
- `bat` is its own multiplexer for `START` without a graphical environment,
  built last.

## Open items

- Standing rule: every step that adds an option updates `bat --help`.
- To decide later: option style when `bat` itself runs on Windows.
- Proposals in the new specifications that the user has not confirmed: `-m`
  applies to its own session only (`subst` is shared); hidden and system
  attributes last until the machine restarts.
- Open: how the DOS context is handed to a nested interpreter.
- Open: what to do when no mount covers the DOS directory, so that it cannot
  be put in the virtual `PATH`.
- Open: what a native program that starts `bat` again inherits
  (`07-command-interpreter-and-batch/08-nested-bat-sessions.md`); whether to
  reset terminal emulator modes left by a crashed program
  (`03-launcher-and-processes/03-processes-and-streams.md`).
- macOS, Windows and ARM are untested.
