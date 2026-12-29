# Progress

## Current situation (2026-12-29)

Done:

- `bat`'s own prompt, first part of
  `07-command-interpreter-and-batch/02-interactive-prompt.md`
  (`src/interpreter/`). Without a command `bat` reads lines from the terminal or
  redirected input, expands and parses them, and runs `ECHO`, `SET`, `CD`,
  `EXIT`, `REM`, the operators, groups and host programs. `tests/session.rs`
  and `tests/terminal.rs`.
- Recorded `cmd.exe` behavior in `tests/reference/`, checked by
  `tests/reference.rs`, `scripts/wine-reference.sh` and, on Windows,
  `tests\reference\verify.cmd`; the rule is in `AI-setup/prompt.txt` and
  `specifications/05-compatibility-and-sources.md`.
- [Remove the daemon design](specifications/03-launcher-and-processes/01-remove-daemon.md).
  `bat` runs `sh` directly on the caller's terminal or streams. The last daemon
  version is commit `6a79fef`.
- "Finding the DOS directory" in
  `09-memory-packaging-and-compatibility/07-installation-layout.md`. `build.rs`
  builds `commands/cmd.rs` as `dos/cmd.exe` (mode 0644) next to `bat`.
  `src/module_file.rs` recognizes it from its ELF symbol table: the data
  `bat_cmd_module` with the interface version, and the function
  `bat_cmd_execute`. `src/dos_directory.rs` searches for it.
- The structure of a command line, first part of
  `07-command-interpreter-and-batch/03-parser-and-expansion.md`:
  `src/command_line/` turns a line or block into commands, `|`, `&&`, `||`,
  `&`, groups and redirections, with quotes, `^` and `REM`. It works on bytes.
- Percent expansion, second part of the same specification:
  `src/expansion/` handles `%name%`, substrings, replacements and, for batch
  files, `%0`-`%9`, `%~1`, `%*` and `%%`. `src/variables.rs` holds the
  variables of a session.

There is no batch interpreter or module loader yet.

`bash scripts/test.sh` passes: 48 tests in the container (offline, vendored
`libc`), the host build and the real-`pwsh` terminal test.

Prompt limitations (`-c`, `-k` and `PROGRAM` still use `sh`):

- Pipes and redirections are refused; `sh -c "..."` works meanwhile.
- No history, completion or line editing; wildcards reach programs unexpanded.
- No virtual paths or drive letters; `CD` and `%PATH%` show native paths.
- `cmd` and `command` are not handled yet; no `%ERRORLEVEL%`, `%CD%`, `SET /A`
  or `SET /P`; `@(` is not handled.
- Names differing only in case (`http_proxy`, `HTTP_PROXY`) share a lookup.
- `ECHO` resets the status to 0, and output ends lines with LF; not verified.
- Redirected input shows no prompt or echo, unlike `cmd.exe`.
- `PROMPT` codes `$D`, `$T`, `$V`, `$N` and `$H` are missing.
- Exit statuses are truncated to 8 bits.

Expansion evidence: Microsoft does not describe these rules; they follow
community knowledge, recorded in `tests/reference/expansion.bat` and checked
with Wine 10.0. `%v:~x%` gives the whole value in Wine, which `bat` follows. An
empty search text (`%v:=x%`) crashes Wine; `bat` treats that `%` as unmatched.
To verify on Windows: `%v:~9%` of a six-character value is empty in `bat`, but
Wine prints the last character, so `scripts/wine-reference.sh` reports that one
difference.

Expansion limitations:

- `%~` with path modifiers (`%~dp0`, `%~$PATH:1`) is refused until virtual
  paths exist.
- `!VAR!`, `FOR` variables and dynamic variables (`%CD%`, `%ERRORLEVEL%`, ...)
  are not there yet.
- Substrings count Unicode characters; `cmd.exe` counts UTF-16 units, which
  differs outside the Basic Multilingual Plane.

Parser behavior not verified against a real `cmd.exe`:

- `&&` binds tighter than `||` (community knowledge; Microsoft does not say).
- `rem&x` splits at `&`, because `rem` must be followed by a delimiter.
- A newline right after `|`, `&&` or `||` is an error without `^`.

Parser limitations:

- A group after `@` (`@(...)`) is not recognized yet.
- A `^` newline between a closing `)` and the next operator is refused.
- Groups nest at most 64 deep (our own limit, against stack exhaustion).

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

Pipes and redirections at the prompt
(`07-command-interpreter-and-batch/06-streams-and-pipelines.md`): the parser
already recognizes them. The parser points above can be checked by adding
cases to `tests/reference/`.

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
