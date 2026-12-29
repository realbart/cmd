# Progress

## Current step

DOS directory already present through an absolute symlinked PATH entry,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for startup PATH import.

- Planned checks: `bash scripts/test-focused.sh --test environment --test
  invocation --test session`; existing PATH alias position and native child
  inheritance; linter.
- Also clarify the requested DOSKEY-compatible interactive behavior in
  `specifications/07-command-interpreter-and-batch/02-interactive-prompt.md`.
- Baseline: `bash scripts/test-focused.sh --test environment --test invocation
  --test session`: 38 passed, one ignored. The refined regression reproduced
  duplicate DOS directory insertion for an absolute symlinked entry.
- Canonical directory identity detects absolute symlinked aliases. Relative
  and empty entries do not replace the stable absolute DOS entry, because
  their meaning changes after `CD`. The same focused command passed 39 tests,
  one ignored; `timeout 120 cargo clippy --offline --all-targets -- -D warnings`
  and `git diff --check` passed. Only Linux was tested.
- DOSKEY-compatible editing and the utility are now explicit in the interactive
  specification; neither is implemented.
- Next: continue remaining environment import and program-resolution work.

## Review verification

The 13 review findings have fixes for Linux; finding 10's non-Linux device
handling remains unverified and is not race-safe for all device drivers.
Real Windows, macOS and ARM remain untested.

- `bash scripts/test.sh`: all recorded steps passed, including 94 container
  tests with one ignored IF test, isolated rollover and Wine-comparison tests,
  host build, PowerShell terminal tests and isolated Wine reference runner.
- `timeout --kill-after=5s 120s bash AI-setup/test-setup.sh`, `timeout 120
  cargo clippy --offline --all-targets -- -D warnings`, and `git diff --check`
  passed. The setup test uses mocks, not a real GPU or container.
- The Wine behavioral fixture comparison and real Windows reference runner were
  not run.

## Previous step: generated module recovery

Review finding 13: generated command-file build recovery,
`specifications/09-memory-packaging-and-compatibility/07-installation-layout.md`.
Status: **done**.

- Planned checks: isolated Cargo build, unchanged cached rebuild, then removal
  and recovery of only its generated `dos/cmd.exe`; focused tests and linter.
- Baseline: `bash scripts/test-focused.sh --test invocation --test session`:
  28 passed, one ignored. The new isolated regression reproduced failure to
  restore `cmd.exe` after a cached build.
- Cargo tracks the generated file. It compiles into `OUT_DIR` and replaces the
  installed file only when contents differ; a build immediately after creation
  can rerun once before becoming fully cached.
- `bash scripts/test-focused.sh --test build_recovery --test invocation --test
  session`: 29 passed, one ignored, including deletion, modification and an
  actual `bat` invocation. `timeout 120 cargo clippy --offline --all-targets
  -- -D warnings` passed. Only Linux was tested.
- Next: run the complete recorded regression suite and report platform limits.

## Previous step: Wine comparison status

Review finding 12: Wine comparison exit status,
`specifications/02-test-harness-and-platform-foundation/06-dos-reference-testing.md`.
Status: **done**.

- Planned checks: isolated mocked Wine comparison for successful, failed and
  timed-out runs, plus explicit intentional batch statuses; existing reference
  runner regression.
- Baseline: `timeout --kill-after=5s 330s python3
  scripts/test-reference-runner.py` passed. A mocked comparison then reproduced
  false success for failure and timeout.
- `timeout --kill-after=5s 90s python3 -B -m unittest discover -s tests -p
  test_wine_comparison.py` passes, covering success, unexpected failure,
  timeout, intentional nonzero and invalid/reserved statuses. The baseline
  reference-runner command also passed again.
- Actual Wine comparison of all behavioral fixtures was not rerun; real Windows
  remains untested. Next: finding 13.

## Previous step: mount parent components

Review finding 11: mount roots containing `..`,
`specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test mappings --test drives
  --test environment`; explicit and configured mounts with parent components,
  including symlink traversal; linter.
- Baseline: `bash scripts/test-focused.sh --test mappings --test drives --test
  environment`: 26 passed. Two new regressions showed wrong drive selection,
  including a symlink-before-parent case.
- Parent-containing roots are resolved using the filesystem at initialization;
  other roots retain their spelling. The same runner passed 28 tests;
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` passed.
  Only Linux was tested. Next: finding 12.

## Previous step: version and startup

Build version and interactive startup,
`specifications/03-launcher-and-processes/02-launch-interpreter.md`.
Status: **done**.

- Use hours since 2026-12-29 00:00 UTC; on overflow, require a separate
  rollover script to advance the patch version and reset the epoch to the
  current UTC midnight.
- For a locale encoding known to exclude emoji, show the ASCII bat instead;
  for unknown encoding or glyph support, retain the emoji.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test terminal`,
  version boundary tests and isolated rollover tests.
- Baseline: `bash scripts/test-focused.sh --test invocation --test terminal`:
  15 passed. Version and banner regressions reproduced the missing behavior.
- The new terminal test also reproduced the missing ASCII-locale banner.
- `bash scripts/test-focused.sh --lib --test invocation --test terminal --test
  version`: 20 passed. `timeout --kill-after=5s 150s python3 -B -m unittest
  discover -s tests -p test_version_rollover.py`: 3 passed.
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` and
  `git diff --check` passed.
- Encoding detection and terminal behavior were tested on Linux only; actual
  glyph support cannot be inferred from the locale. Cargo may reuse a cached
  binary without updating its build number.

## Previous step: configuration FIFO

Review finding 10: non-regular configuration files,
`specifications/01-contracts-and-platform-scope/05-configuration-file.md`.
Status: **done on Linux**; other Unix platforms remain unverified.

- Planned checks: `bash scripts/test-focused.sh --test mappings`; a bounded
  FIFO regression; linter.
- Baseline: `bash scripts/test-focused.sh --test mappings`: 7 passed.
- The new bounded FIFO test timed out before the fix. Opening with
  `O_NONBLOCK | O_NOCTTY` and checking the opened file type makes the FIFO
  test and all 8 mapping tests pass; `timeout 120 cargo clippy --offline
  --all-targets -- -D warnings` passed.
- Baseline after the FIFO fix: `bash scripts/test-focused.sh --test mappings`:
  8 passed. The new device test failed with ENXIO before type validation.
- Linux now validates an `O_PATH` descriptor and reopens that pinned regular
  file via `/proc/self/fd`, reporting failures explicitly. The same runner
  passed 10 tests, including FIFO, device and symlink; `timeout 120 cargo
  clippy --offline --all-targets -- -D warnings` passed.
- Other Unix platforms retain nonblocking open and may still block in a
  special device driver; those platforms are untested. Next: finding 11.

## Previous step: launcher output errors

Review finding 9: launcher output errors,
`specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test invocation`;
  a Linux `/dev/full` regression for help and version; linter.
- Baseline: `bash scripts/test-focused.sh --test invocation`: 9 passed.
  The new `/dev/full` test failed because help returned success.
- The same command passed 11 tests after the fix, including closed-pipe
  handling; `timeout 120 cargo clippy --offline --all-targets -- -D warnings`
  passed. The failing-device test was run on Linux only.

## Previous step: empty environment values

Review finding 8: imported empty environment values,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test session --test expansion`;
  inherited empty value, child inheritance and `SET` deletion; linter.
- Baseline: `bash scripts/test-focused.sh --test session --test expansion`:
  24 passed, one ignored. The new session test reproduced the missing value.
- Empty inherited values now remain visible until `SET name=` removes them.
  The same focused command passed 25 tests, one ignored; `timeout 120 cargo
  clippy --offline --all-targets -- -D warnings` passed.
- Next action: review finding 9, help output errors.

## Previous step: executable access

Review finding 7: effective executable access,
`specifications/07-command-interpreter-and-batch/07-program-resolution.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session`;
  a non-executable earlier candidate followed by an executable one; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session`:
  25 passed, one ignored. The new non-executable-first test reproduced an
  access error instead of searching the later PATH entry.
- Unix search now checks effective access. The same focused command passed 26
  tests, one ignored; `timeout 120 cargo clippy --offline --all-targets --
  -D warnings` passed. Only Linux was tested.
- Next action: review finding 8, inherited empty environment values.

## Previous step: non-UTF-8 PATH

Review finding 6: lossy PATH lookup,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session`;
  a non-UTF-8 PATH alongside a real U+FFFD directory, and linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session`:
  24 passed, one ignored. The new non-UTF-8 PATH test reproduced an erroneous
  collision in a real U+FFFD directory.
- Lookup now reports non-UTF-8 PATH instead of replacing bytes. The same
  focused command passed 25 tests, one ignored; `timeout 120 cargo clippy
  --offline --all-targets -- -D warnings` passed.
- Next action: review finding 7, effective executable access.

## Previous step: pipeline capacity

Review finding 5: pipeline signal forwarding,
`specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done**, with a documented 64-part limit.

- Planned checks: `bash scripts/test-focused.sh --test session --test terminal`;
  boundary tests for the supported pipeline size; linter.
- Baseline: `bash scripts/test-focused.sh --test session --test terminal`:
  19 passed, one ignored. The new boundary test failed because a 65-part
  pipeline ran instead of being rejected.
- Pipelines above the 64-child tracking capacity now fail before starting.
  The same focused command passed 20 tests, one ignored; `timeout 120 cargo
  clippy --offline --all-targets -- -D warnings` passed.
- Next action: review finding 6, lossy non-UTF-8 PATH lookup.

## Previous step: AI setup handoff

Review finding 4: local AI setup handoff, as a separate setup task. Status:
**done**.

- Planned checks: `timeout --kill-after=5s 120s bash AI-setup/test-setup.sh`,
  including a regression proving that the agent receives the handoff contract.
- `timeout --kill-after=5s 120s bash AI-setup/test-setup.sh`: baseline passed;
  after adding a handoff assertion it failed because no instruction was passed.
  The setup now appends the handoff contract without changing `prompt.txt`.
  The mock executes prompt assembly and checks the actual prompt; the same
  bounded test passed afterward.
- Actual model, GPU and container execution were not tested.
- Next action: review finding 5, bounded pipeline signal forwarding.

## Previous step: native PATH conversion

Review finding 3: unrepresentable native PATH,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session`;
  a regression proving that no current-directory program runs when every PATH
  entry is unrepresentable; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session`:
  22 passed, one ignored. The new child-process test then reproduced execution
  from the current directory when all PATH entries were omitted.
- Native execution now fails explicitly when an explicitly set PATH translates
  to no directories. The same focused command passed 23 tests, one ignored;
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` passed.
- Next action: review finding 4, as a separate AI setup task.

## Previous step: case-lookup errors

Review finding 2: directory scan errors and case collisions,
`specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test drives --test environment
  --test session`; an unreadable but writable directory regression; linter and
  relevant regressions.
- Baseline: `bash scripts/test-focused.sh --test drives --test environment
  --test session`: 27 passed, one ignored. The same command then reproduced
  creation of a differently cased file in a non-readable directory.
- Directory scanning now propagates errors rather than guessing, while exact
  names still work. The same focused command passed 28 tests, one ignored;
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` passed.
- Next action: review finding 3, native PATH with no representable entries.

## Previous step: reference-runner safety

Review finding 1 in `REVIEW.md`; reference-test workflow in
`specifications/05-compatibility-and-sources.md`. Status: **done**, with real
Windows verification outstanding.

- Preserve unrelated contents of `%TEMP%` when `tests/reference/verify.cmd`
  creates and removes its scratch directory.
- Planned checks: existing `bash scripts/test-focused.sh --test reference`;
  a bounded regression with a private Wine prefix and private temporary
  directory, covering existing directories, collisions and normal comparison;
  `bash scripts/test.sh`. Real Windows remains separately untested.
- Baseline: `bash scripts/test-focused.sh --test reference` passed all four
  tests. `timeout --kill-after=5s 330s python3 scripts/test-reference-runner.py`
  then reproduced the deletion of a sentinel under an isolated Wine prefix.
- `tests/reference/verify.cmd` creates a scratch directory with `mkdir`, never
  reuses an existing candidate and fails after 100 unsuccessful attempts.
  Directory-access and cleanup failures are reported. The new isolated Wine
  test covers an existing legacy directory, an occupied candidate, concurrent
  runs, comparison failures, exhausted candidates and a missing TEMP.
- Initial test setup incorrectly passed a quoted script path to Wine, and Wine
  ignored the inherited TEMP; the test was corrected to set TEMP inside a
  wrapper before it reproduced the intended failure. No shared TEMP directory
  was used.
- `timeout --kill-after=5s 330s python3 scripts/test-reference-runner.py`:
  passed after the fix. `bash scripts/test.sh`: 75 passed, one ignored, host
  build, pwsh terminal and the new reference-runner regression passed.
- Wine 10.0 was used with a private prefix; Windows has not been tested. The
  Wine test skips when Wine is unavailable. No Rust code was changed.
- Next action: review finding 2, directory scan errors and case collisions,
  with a bounded failing regression before implementation.

## Previous step: PATH import

Specifications: `06-virtual-paths-and-environment/05-environment-import.md`
steps 2 and 3 (`PATH`), with the part of
`07-command-interpreter-and-batch/07-program-resolution.md` that finds host
programs through it: current directory first, then `PATH`, without regard to
case. `PATHEXT`, module loading and batch files are not part of this step.
Status: **done for this scoped part**; the environment specification's full
acceptance remains open.

- PATH is translated for the prompt and back for native children; missing
  representations are reported without printing their values. DOS directory
  insertion preserves an existing entry's position. Lookup searches the
  current directory and then PATH with the existing case-collision rule.
- Baseline: `bash scripts/test.sh`, 67 passed, one ignored, host build and
  pwsh terminal passed. Initial `tests/environment.rs`, `tests/reference.rs`
  and `tests/session.rs` runs failed as expected before implementation.
- `bash scripts/test-focused.sh --test environment --test reference --test session`:
  passed, 25 tests and one ignored. Additional focused environment run:
  seven passed.
- `bash scripts/test.sh`: 75 passed, one ignored, host build and pwsh terminal
  passed. `timeout 120 cargo clippy --offline --all-targets -- -D warnings`:
  passed.
- `bash scripts/wine-reference.sh tests/reference/programs.bat` printed both
  recorded lines with Wine 10.0, but exited 1; Wine retained a failure status
  for the batch. Windows has not verified this reference.
- Limitations: `cmd.exe` is a non-executable module and cannot yet be loaded;
  extension search and batch dispatch are not implemented. Unrepresentable
  inherited directories remain available to native children but are not
  searched by bat; translating changed PATH entries may omit them with a
  warning. Symlinks, duplicate environment names, non-Unicode paths and
  nested sessions need further acceptance coverage. Windows, macOS and ARM
  remain untested.
- Next action: address the open review findings in `REVIEW.md` first, one
  bounded step at a time; then continue the remaining environment import and
  program-resolution dependencies, including native module loading.

## Current situation (2026-12-29)

Done:

- Drives and paths at the prompt, first part of
  `06-virtual-paths-and-environment/03-virtual-path-resolution.md`, with the
  case rule of `04`: a current drive and a directory per drive, `CD [/D]`,
  `X:`, `$P`, `%CD%` and redirection targets. `src/virtual_path.rs` (notation),
  `src/lookup.rs` (names on disk), `src/drives.rs` (session state). Checked by
  `tests/drives.rs` and `tests/reference/directories.bat`, which agrees with
  Wine 10.0; to verify on Windows.

- `HOMEDRIVE`, `HOMEPATH` and `USERPROFILE` at the prompt, from step 4 of
  `06-virtual-paths-and-environment/05-environment-import.md`, with the
  translation of a native path through the mount table that it needs
  (`MountTable::windows_path`). Checked by `tests/mappings.rs` and
  `tests/session.rs`. `-c`, `-k` and `PROGRAM` still use `sh` and do not get
  them. Symbolic links in the home directory are not resolved.

- The mount table of a new session
  (`06-virtual-paths-and-environment/01-mapping-initialization.md`): `/` on
  `A:`, then `[mounts]` of `/etc/bat/config.ini` and `~/.bat/config.ini`, then
  `-m`. An invalid value or file stops `bat` with the file and line.
  `src/mappings.rs`, `src/configuration.rs`; `tests/mappings.rs` and
  `tests/invocation.rs`. Paths are not translated yet.

- Redirections and pipes at the prompt
  (`07-command-interpreter-and-batch/06-streams-and-pipelines.md`). Redirections
  swap the handles of `bat` itself, so they cover internal commands, groups and
  programs; `NUL` leads nowhere. Each part of a pipe runs in a forked copy of
  `bat`, so it cannot change the session. `src/interpreter/redirection.rs`,
  `src/interpreter/pipeline.rs`, `src/platform/`. Checked by
  `tests/reference/streams.bat`, `tests/session.rs` and `tests/terminal.rs`.
  These tests were written first but not run before the implementation.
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

`bash scripts/test.sh` passes: 75 tests in the container (offline, vendored
`libc`), one ignored (multiline `IF`), the host build and the real-`pwsh`
terminal test.

Mount limitations:

- `[exclude]`, `[startup]` and `[environment]` are refused as not supported yet,
  so that nothing the user wants hidden is silently shown.
- Drive names, `[mounts]` and `-m` follow the syntax proposed in
  `01-contracts-and-platform-scope/05-configuration-file.md`.
- Loading the files from their real places is not covered by a test.
- A `bat` started inside a session does not get the `-m` of the outer one.

Prompt limitations (`-c`, `-k` and `PROGRAM` still use `sh`):

- A pipe forks `bat`, where `cmd.exe` starts `cmd /S /D /c` for each part and
  so parses it a second time. That second parsing is not imitated.
- A redirection that fails is reported on the standard error of before the
  line, and the status is 1.
- The status of a part of a pipe is 8 bits wide, so 9009 arrives as 49.
- No history, completion or line editing; wildcards reach programs unexpanded.
- Programs get their arguments as typed: `type`-like programs do not understand
  `C:\...`, only relative names with the right casing.
- `PATH` and host program lookup use virtual paths; native programs still get
  native paths, with the conversion limitations noted above.
- A drive or directory that exists only because something is mounted below it
  cannot be made current. Network and device paths (`\\...`) are refused.
- Trailing dots and spaces in names are not stripped, and only `NUL` is known
  as a device name.
- `cmd` and `command` are not handled yet; no `%ERRORLEVEL%`, `SET /A`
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

Streams evidence, `tests/reference/streams.bat`: Wine does not isolate the parts
of a pipe, so lines 11, 12 and 14 follow what is documented for `cmd.exe`, as do
the error messages. `scripts/wine-reference.sh` reports those differences.
To verify on Windows: the whole case.

Expansion limitations:

- `%~` with path modifiers (`%~dp0`, `%~$PATH:1`) is refused until virtual
  paths exist.
- `!VAR!`, `FOR` variables and dynamic variables other than `%CD%`
  (`%ERRORLEVEL%`, ...)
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
- A nested `bat` does not yet inherit its parent's session or mappings.
- `cargo install` would install `bat` without `dos/`.

## Next action

When the relevant environments are available, verify the platform-specific
fixes, especially non-Linux configuration opening and the reference runner
on real Windows. Otherwise continue the remaining environment import
acceptance and program-resolution dependencies, including native module
loading.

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
