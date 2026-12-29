# Progress

## Current situation (2026-12-29)

Done:

- [Remove the daemon design](specifications/03-launcher-and-processes/01-remove-daemon.md).
  `bat` runs `sh` directly on the caller's terminal or streams. The last daemon
  version is commit `6a79fef`.
- "Finding the DOS directory" in
  `09-memory-packaging-and-compatibility/07-installation-layout.md`. `build.rs`
  builds `commands/cmd.rs` as `dos/cmd.exe` (mode 0644) next to `bat`.
  `src/module_file.rs` recognizes it from its ELF symbol table: the data
  `bat_cmd_module` with the interface version, and the function
  `bat_cmd_execute`. `src/dos_directory.rs` searches for it.

There is no batch interpreter or module loader yet.

`bash scripts/test.sh` passes: 15 tests in the container (offline, vendored
`libc`), the host build and the real-`pwsh` terminal test. The four tests in
`tests/dos_directory.rs` failed before the change, as expected.

Limitations:

- Recognition only knows 64-bit little-endian ELF, so on macOS and Windows
  `bat` would find no `cmd.exe`.
- The skipping of files owned by another user is not tested; it needs a second
  user.
- `execute` in `cmd.exe` has no context or arguments yet; that interface is
  still to be designed.
- A nested `bat` puts the DOS directory in `PATH` once more.
- `cargo install` would install `bat` without `dos/`.

## Next action

Parsing and tokenizing of command lines, then session state.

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
