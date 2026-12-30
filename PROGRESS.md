# Progress

Newly added specifications do not automatically take priority over existing
work; select steps using the documented priorities and dependencies.

## User clarification: session environment and executable files

The user superseded the previous direct-program environment decision: all
invocation forms should use the session environment. Add the DOS directory at
explicit `bat` startup, and pass the resulting PATH to native programs; do not
re-add it for child programs or nested `cmd`, and respect explicit PATH edits.
If the native DOS path cannot be represented in Linux PATH, warn and continue;
warning verbosity must eventually be configurable. A native-executable file
is run natively even with an `.exe` extension; Windows-style extension and
product dispatch apply to files without native execute permission.

The startup session environment reaches prompt-session children, direct
programs, and the temporary `-c`/`-k` shells. The latter still use `sh`,
which can itself change the environment; nested sessions, batch dispatch and
product module loading remain incomplete. Select implementation steps by the
existing priorities and dependencies.

## User clarification: unrepresentable Linux names

The user proposes an optional Bat-specific `EnablePosixNames` mode to access
filenames with Windows-forbidden characters. Listings should show such names
regardless; access requires enabling the mode and quoting the path. `C:`
always denotes the drive, while the literal local directory requires
`".\C:"` with the mode enabled. Configuration, lifetime and escaping of
quotes are unresolved. This proposal is specified, not implemented, and is
not a Windows behavior claim. It does not take priority over existing work.

For a known individual native path that cannot be represented as a Windows
path because a component contains `:`, warn and leave it untranslated until
Windows/WSL and Wine behavior is researched. A valid mount can still provide
a representable Windows name; `^` alone is not covered by this rule. Research
possible 8.3 aliases such as `~1` without assuming they exist or work for WSL.
This individual-path warning is specified but **not implemented yet**.

## PATH separator experiment

- `tests/environment.rs` records the Linux experiment: the path `a:b`
  can be accessed directly, but literal, quoted, backslash-escaped and
  caret-escaped colons do not make one native PATH entry for `/bin/sh` or
  Rust's native program lookup. A symlink without a colon works in PATH.
- `bash scripts/test-focused.sh --test environment` passed (21 tests).
  Real Windows/WSL and Wine behavior for these names and escaping was not
  tested. This experiment does not implement the session PATH changes above.

## Current step

Run executable native text without a shebang consistently from the prompt,
`specifications/03-launcher-and-processes/03-processes-and-streams.md` and
`specifications/07-command-interpreter-and-batch/07-program-resolution.md`.
Status: **done for native executable-text fallback on Linux**.

- Scope: the existing native executable-text fallback at the prompt; preserve
  arguments, session environment, streams, status and terminal behavior.
  Windows extension/module dispatch and replacement of the temporary
  shell-based `-c`/`-k` routes remain separate steps.
- Planned checks: `bash scripts/test-focused.sh --test environment --test
  session --test invocation --test dos_directory --test terminal --test
  reference`; check an executable `.exe`-named text file, paths and arguments
  with spaces, shell metacharacters, environment, input and exit status.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation --test dos_directory --test terminal --test reference`
  passed (78 passed, 1 ignored).
- Red: the same runner failed both new regressions because the prompt reports
  `Exec format error` instead of starting executable text without a shebang.
  One earlier test run was interrupted before a result was received.
- Attempt 1: share the existing shell fallback between direct programs and
  prompt children when native execution reports an unrecognized format.
  The original arguments remain data and the fallback receives the session
  environment; `/bin/sh` can still change it.
- Review: checked `.exe`-named executable text, spaces and shell metacharacters,
  session variables, input followed by more prompt commands, signal status,
  and terminal restoration after a killed fallback. Existing native and
  direct-program regression tests remain in the runner.
- Verification: `bash scripts/test-focused.sh --test environment --test session
  --test invocation --test dos_directory --test terminal --test reference`
  passed (82 passed, 1 ignored). `timeout --kill-after=5s 120s cargo clippy
  --offline --locked --all-targets -- -D warnings`, `timeout --kill-after=5s
  120s cargo build --offline --locked`, and `git diff --check` passed. The
  local debug binary was rebuilt.
- `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` passed
  all four real PowerShell terminal cases.
- Windows/WSL, Wine, macOS and ARM were not tested. Replacing `-c`/`-k`
  shell syntax, nested sessions, native argument translation and the proposed
  optional filename mode remain incomplete. Select the next ready step by
  established priorities and dependencies.

## Previous step: shell-route startup session environment

Pass the startup session environment to the temporary `-c` and `-k` shell
routes, `specifications/03-launcher-and-processes/02-launch-interpreter.md`
and `specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done for the temporary shell routes on Linux**.

- Scope: startup environment of the existing shell routes, including the
  shell retained by `-k`. Preserve subsequent PATH edits. Replacing shell
  syntax with the Bat interpreter, nested `cmd` and argument translation remain
  separate work.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  environment --test dos_directory --test terminal`; check missing, empty,
  non-Unicode and aliased PATH, startup HOME variables, continued `-k` input,
  PATH edits, native lookup, unrepresentable DOS paths, streams and terminals.
- Baseline: `bash scripts/test-focused.sh --test invocation --test environment
  --test dos_directory --test terminal` passed (54 passed).
- Red: the same runner failed three new regressions: `-c` omits startup
  session variables, `-k` omits startup PATH, and a native executable in the
  DOS directory is not found.
- Attempt 1: apply the same constructed session environment to the shell
  routes. Start `/bin/sh` explicitly, including on `-k` continuation, so
  missing or edited PATH and a shadowing DOS `sh` do not prevent the shell
  from starting. Subsequent PATH edits are not replaced with the startup PATH.
- Review: checked missing, empty, non-Unicode and symlink-aliased PATH, a
  colon-containing DOS path and privacy-safe warning, ambiguous HOME error,
  actual native lookup, continued `-k` input and PATH replacement or clearing.
- Verification: `bash scripts/test-focused.sh --test invocation --test
  environment --test dos_directory --test terminal` passed (57 passed).
  `timeout --kill-after=5s 120s cargo clippy --offline --locked --all-targets
  -- -D warnings`, `timeout --kill-after=5s 120s cargo build --offline
  --locked`, and `git diff --check` passed. The local debug binary was rebuilt.
- `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` passed
  all four real PowerShell terminal cases.
- Limitation: `-c`/`-k` still use `/bin/sh`, not the Bat interpreter; `sh`
  can itself alter inherited variables. Windows/WSL, Wine, macOS and ARM were
  not tested. Next iteration: select one ready step using the established
  priorities; nested sessions and argument-path translation remain incomplete.

## Previous step: direct startup session environment

Give directly started native programs the startup session environment,
`specifications/03-launcher-and-processes/02-launch-interpreter.md` and
`specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for direct native programs on Linux**.

- Scope: direct `bat PROGRAM [ARGS]...`, including executable-text fallback.
  Leave the temporary `-c`/`-k` routes, native argument translation, and nested
  sessions for separate steps.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  environment --test dos_directory --test terminal`; cover startup PATH,
  existing aliases, missing and non-Unicode PATH, session HOME variables,
  native program lookup and executable-text fallback while retaining argument,
  status, stream, signal and terminal behavior.
- Baseline: `bash scripts/test-focused.sh --test invocation --test environment
  --test dos_directory --test terminal` passed (50 passed).
- Red: the same runner failed three new regressions: the direct route does not
  receive startup session variables, does not prepend DOS to a non-Unicode
  native PATH, and cannot find an executable in the added DOS directory.
- Attempt 1: build a session for the direct route and apply its environment
  both to the native program and the executable-text fallback. Update the old
  direct-environment expectations, retaining the temporary shell-route tests.
  The baseline runner passed (53 passed).
- Review: added checks for an inherited DOS symlink alias, empty PATH, native
  DOS path separator warnings, fallback PATH and USERPROFILE, and an ambiguous
  HOME that must stop the child without disclosing its path.
- Verification: `bash scripts/test-focused.sh --test invocation --test
  environment --test dos_directory --test terminal` passed (54 passed).
  `timeout --kill-after=5s 120s cargo clippy --offline --locked --all-targets
  -- -D warnings`, `timeout --kill-after=5s 120s cargo build --offline
  --locked`, and `git diff --check` passed. The local debug binary was rebuilt.
- `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` passed
  all four real PowerShell terminal cases.
- Windows/WSL, Wine, macOS and ARM were not tested. `-c`/`-k`, nested
  sessions and native argument translation still do not implement the common
  session-context contract. Next iteration: select one ready step by the
  established priorities and dependencies.

## Previous step: prompt-session native PATH

Pass the prompt session's startup DOS directory to native child PATH,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`
and `specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for prompt-session native children on Linux**.

- Scope: initialization and native children of a prompt session only. Do not
  reinsert the DOS directory after a session PATH edit or deletion. Other
  invocation forms and nested interpreters remain separate work.
- Planned checks: `bash scripts/test-focused.sh --test environment --test
  dos_directory --test session --test reference`; verify startup insertion,
  inherited aliases and positions, missing and empty PATH, non-Unicode data,
  PATH edits and deletion, and warning for an unrepresentable native DOS path.
- Baseline: `bash scripts/test-focused.sh --test environment --test
  dos_directory --test session --test reference` passed (48 passed, 1 ignored).
- Red: `bash scripts/test-focused.sh --test environment --test dos_directory`
  fails as expected: an absent inherited PATH is still absent in the child,
  and a colon-containing DOS directory is not warned about. An initial run
  exposed a nested test placement; it was corrected before this red run.
- Attempt 1: retain the inherited native entries and absolute DOS aliases at
  their original positions; add the DOS directory once when it is visible in
  the session and no stable alias was inherited. Warn without printing the
  directory when it cannot be represented in native PATH. A later PATH edit or
  deletion uses the existing changed-PATH handling and does not restore DOS.
- Verification after review: `bash scripts/test-focused.sh --test environment
  --test dos_directory --test session --test reference --test terminal --test
  invocation` passed (71 passed, 1 ignored). The recorded tests also execute a
  native program found in DOS, then show it is no longer found after a PATH edit.
- `timeout --kill-after=5s 120s cargo clippy --offline --locked --all-targets
  -- -D warnings`, `timeout --kill-after=5s 120s cargo build --offline
  --locked`, and `git diff --check` passed. The local debug binary was rebuilt.
- `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` passed
  all four real PowerShell terminal cases.
- `timeout --kill-after=5s 120s cargo fmt --all -- --check` failed because the
  repository does not conform to default rustfmt across many files, including
  untouched `build.rs`; no repository-wide reformat was performed.
- Windows/WSL and Wine were not tested. Direct `PROGRAM`, `-c`, `-k`, nested
  sessions and native argument translation still do not implement the common
  session-context contract. Next iteration: select one ready step under the
  established priorities; do not assume those routes are already consistent.

## Previous step: direct native programs

Start a directly specified native program without changing its inherited
environment, `specifications/03-launcher-and-processes/02-launch-interpreter.md`
and `specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for the direct native-program route on Linux**.

- Scope: the direct `PROGRAM [ARGS]...` route only; `-c`, `-k`, session
  execution and native argument-path translation remain unchanged.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  terminal --test environment --test dos_directory`; preserve missing and
  unusual native environment variables, arguments, streams, child status and
  terminal behavior.
- Baseline: `bash scripts/test-focused.sh --test invocation --test terminal
  --test environment --test dos_directory` passed (44 passed).
- Red: the same runner failed the new direct-program regression (44 passed,
  1 failed): `sh` removed an inherited native variable containing a dot.
- Attempt 1: the runner passed the native-environment regression but failed
  executable-text fallback when PATH did not contain `sh`; the fallback could
  not start (45 passed, 1 failed).
- Attempt 2: run native programs directly; when the OS rejects the executable
  format, retain executable-text behavior through `/bin/sh`. Missing programs
  and permission failures retain statuses 127 and 126 respectively.
- Verification: `bash scripts/test-focused.sh --test invocation --test
  terminal --test environment --test dos_directory` passed (46 passed),
  including the final promoted files. `timeout --kill-after=5s 120s cargo
  clippy --offline --all-targets -- -D warnings`, `timeout --kill-after=5s
  120s cargo build --offline --locked`, `timeout --kill-after=5s 200s python3
  scripts/test-pwsh-terminal.py` and `git diff --check` passed. PowerShell
  worked directly, via `bat`, and via `bat > bash`; the debug binary was
  rebuilt.
- Review: unchanged native environment, including absent PATH and native names
  unacceptable to `sh`, now reaches direct binaries; arguments, executable
  text, start failures, signals and terminal restoration have bounded tests.
  Executable-text fallback still inherits shell behavior.
- Limitations: Linux only; macOS, Windows and ARM were not tested. `-c` and
  `-k` still use `sh`; native argument-path translation remains unimplemented.
- Next action: select the next ready small step using the documented priority
  and dependencies, without automatically prioritizing newer specifications.

## Previous step: ELF marker bounds

Reject a `cmd.exe` whose marker lies outside its declared ELF section,
`specifications/09-memory-packaging-and-compatibility/07-installation-layout.md`.
Status: **done for the ELF marker bounds on Linux**.

- Planned checks: `bash scripts/test-focused.sh --test dos_directory`; the
  intact generated module remains recognizable, while a malformed candidate
  whose marker bytes fall outside its section is skipped.
- Baseline: `bash scripts/test-focused.sh --test dos_directory` passed
  (5 passed).
- Red: `bash scripts/test-focused.sh --test dos_directory` failed the new
  regression because the malformed candidate was selected instead of the
  intact one (5 passed, 1 failed).
- Change: read the marker only within the section's declared file range.
- Verification: `bash scripts/test-focused.sh --test dos_directory` passed
  (6 passed); `timeout --kill-after=5s 120s cargo clippy --offline
  --all-targets -- -D warnings`, `timeout --kill-after=5s 120s cargo build
  --offline --locked`, and `git diff --check` passed. The host debug binary
  was rebuilt.
- Review: checked overflow and file bounds through the existing slice helper;
  the regression also confirms the intact candidate is still selected.
- Limitations: Linux only; this is not complete ELF validation or native
  module loading. Windows, macOS and ARM were not tested.
- Next action: select the next ready small step by the documented priority and
  dependencies; do not automatically prioritize the latest specification.

## Previous step: raw command syntax

Retain raw command syntax as a prerequisite for native argument translation,
`specifications/07-command-interpreter-and-batch/03-parser-and-expansion.md`
and `specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for raw command retention on Linux**.

- Planned checks: `bash scripts/test-focused.sh --test command_line --test
  reference --test session --test environment`; retain quoted and unquoted
  carets, redirection boundaries, operators, remarks and non-UTF-8 bytes while
  keeping the existing interpreted command text and execution behavior.
- Scope: record raw parsed syntax only; automatic native-path translation
  remains disabled until its remaining prerequisites are implemented.
- Baseline: `bash scripts/test-focused.sh --test command_line --test reference
  --test session --test environment` passed (53 passed, one ignored).
- Red: `bash scripts/test-focused.sh --test command_line --test reference
  --test session --test environment` failed the new parser regression as
  expected because raw command syntax is not retained.
- Change: parsed commands retain their input syntax before caret removal,
  excluding parsed redirections and carriage returns. Existing execution
  continues to use the caret-processed command text.
- Verification: `bash scripts/test-focused.sh --test command_line --test
  reference --test session --test environment` passed (54 passed, one ignored);
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` and
  `git diff --check` passed.
- Review: the retained bytes preserve quotes, continuation escapes, remarks
  and non-UTF-8 data while omitting redirections; existing parsing and
  execution checks remain unchanged.
- Limitations: Linux only; `IF` is still ignored. Native argument translation
  is not implemented and does not yet consume the retained syntax.
- Next action: select the next ready step by the documented priority and
  dependencies; do not automatically prioritize the latest specification.

## Previous step: DOS path separator

Construct session PATH when the DOS directory contains the native PATH
separator, `specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done on Linux**.

- Planned checks: `bash scripts/test-focused.sh --test dos_directory --test
  environment --test session --test invocation`; a product directory containing
  `:` mapped to a Windows drive, the unmapped warning case, original native
  child PATH and existing DOS alias, empty and absent PATH regressions.
- Baseline: `bash scripts/test-focused.sh --test dos_directory --test
  environment --test session --test invocation` passed (53 passed, one ignored).
- Red: `bash scripts/test-focused.sh --test dos_directory --test environment
  --test session --test invocation` failed the new DOS regression as expected:
  startup reported `path segment contains separator ':'`.
- Change: build the session view directly from the inherited PATH and DOS
  directory without joining the latter into a native list. Missing PATH stays
  distinct from an empty PATH; omitted DOS aliases are counted once.
- Verification: `bash scripts/test-focused.sh --test dos_directory --test
  environment --test session --test invocation` passed (54 passed, one ignored);
  `timeout 120 cargo clippy --offline --all-targets -- -D warnings` and
  `git diff --check` passed.
- Review: mapped and unmapped DOS paths containing `:`, absent and empty PATH,
  visible and unrepresentable aliases, and unchanged native children are
  covered. No other session or native PATH handling was changed.
- User follow-up: WSL-style UNC path support is now required in
  `specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`;
  it is not implemented, and Wine support is not verified.
- Limitations: Linux only; `IF` remains ignored. WSL, Windows and Wine were
  not tested. Tracking injected entries after a PATH edit remains open.
- Next action: select the next ready small step from the specifications.

## Previous step: command-form PATH

Preserve the caller's native PATH for the temporary shell-based command forms,
`specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for the temporary shell-based route on Linux**.

- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  dos_directory --test environment --test session`; `-c`, `-k` and direct
  programs receive the caller's PATH, including deliberate DOS entries and
  non-Unicode bytes; DOS discovery is still verified through the session view.
- Scope: remove the temporary native DOS injection only; implementing CMD
  parsing for these forms and native launcher rediscovery remain separate work.
- Baseline: `bash scripts/test-focused.sh --test invocation --test
  dos_directory --test environment --test session` passed (52 passed, one
  ignored).
- Red: `bash scripts/test-focused.sh --test invocation --test dos_directory
  --test environment --test session` failed the new invocation test as
  expected: the temporary shell received an injected DOS prefix. The DOS
  discovery tests passed after moving their checks to the session view.
- Change: the temporary shell inherits the caller's environment without a
  product-added DOS entry. Explicitly supplied DOS entries remain intact.
  DOS-directory discovery tests now check the session PATH instead.
- Verification: `bash scripts/test-focused.sh --test invocation --test
  dos_directory --test environment --test session` passed (53 passed, one
  ignored); `timeout 120 cargo clippy --offline --all-targets -- -D warnings`
  and `git diff --check` passed.
- Review: the change removes the override rather than reconstructing native
  bytes; shell search, direct commands, `-k` continuation, DOS discovery and
  session PATH regressions passed.
- Limitations: Linux only; `IF` remains ignored. The temporary shell can itself
  initialize an absent PATH, and CMD parsing for these forms is not implemented.
  Distinguishing automatically injected entries after a session PATH edit and
  native `bat` rediscovery remain open.
- Next action: select the next ready small step from the specifications.

## Previous step: unchanged prompt-session PATH

Preserve the caller's unchanged native PATH for programs started from a
session, `specifications/06-virtual-paths-and-environment/05-environment-import.md`
and `specifications/06-virtual-paths-and-environment/06-native-process-boundary.md`.
Status: **done for unchanged prompt-session PATH on Linux**.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; inherited PATH unchanged with omitted entries, DOS aliases,
  relative entries, empty and absent PATH, and case-distinct native variable
  names; explicitly changed PATH and existing session behavior remain covered.
- Scope: the interactive session's unchanged native PATH only; changed PATH
  and the separate `-c`/`-k` shell route remain outside this step.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (47 passed, one ignored).
- Red: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` failed four environment tests as expected: native PATH
  incorrectly included the injected DOS directory or existed when absent.
- Change: keep the injected DOS directory only in the session view and inherit
  the caller's native environment unchanged until PATH is explicitly changed.
  Corrected earlier tests that expected the injected directory in native PATH.
- Verification: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (48 passed, one ignored); `timeout 120 cargo clippy
  --offline --all-targets -- -D warnings` and `git diff --check` passed.
- Review: unchanged PATH preserves original bytes and case-distinct names by
  inheriting them directly; explicitly setting PATH still replaces matching
  native names and uses the existing conversion and diagnostics.
- Limitations: Linux only; the `IF` test remains ignored. The shell-based
  `-c`/`-k` route still injects DOS into native PATH; handling automatically
  injected entries after a session PATH edit and native `bat` rediscovery also
  remain open.
- Next action: select the next ready small step, taking the outstanding native
  process-boundary requirements into account.

## Previous step: non-directory PATH entries

Continue program search past a PATH entry that is not a directory,
`specifications/07-command-interpreter-and-batch/07-program-resolution.md`.
Status: **done**.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; a non-directory PATH entry before a working executable,
  explicit-path errors, case-collision errors and existing search regressions.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (46 passed, one ignored).
- Regression: `bash scripts/test-focused.sh --test environment
  non_directory_path_entries_do_not_hide_later_programs` failed as expected:
  searching stopped at `Not a directory (os error 20)` instead of running the
  later program.
- Change: bare-name search skips `NotADirectory` I/O errors, while explicit
  paths, ambiguous names and other I/O failures remain errors. The test covers
  regular files, symlinks to files, explicit paths and later case collisions.
- Verification: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (47 passed, one ignored); `timeout 120 cargo clippy
  --offline --all-targets -- -D warnings` and `git diff --check` passed.
- Review: the exception is limited to an impossible file-as-directory search
  candidate and does not change shared path lookup or native child PATH.
- Limitations: verified on Linux only; the ignored `IF` test remains unimplemented.
- Next action: select the next ready small step from the specifications.

## Previous step: changed general path lists

Translate changed general path lists for native children,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for changed general path lists on Linux.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; mixed native and Windows paths, unmapped entries,
  ambiguous separators, empty/relative entries, case collisions and PATH
  regressions; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (44 passed, one ignored).
- Red: the same runner failed only the two new changed-list regressions:
  native children received the session's Windows-form list and collisions in
  translatable lists were not checked.
- Lists containing only absolute Windows or Linux paths are translated in
  order. Unrepresentable native separators preserve the whole original value
  without warning; invalid lists and non-Unicode data are also untouched.
  Case collisions in translatable lists fail without exposing values. PATH
  retains its separate behavior.
- Final `bash scripts/test-focused.sh --test environment --test session --test
  invocation`: 46 passed, one ignored (unimplemented IF), including round-trip,
  mixed paths, unmapped entries, native mount names with colons and collision
  cases in either order. `timeout 120 cargo clippy --offline --all-targets
  -- -D warnings` and `git diff --check` passed.
- Only Linux was tested. The broader environment-import and program-resolution
  acceptance work is not complete.
- Next: select the next ready environment-import or program-resolution step.

## Previous step: imported path lists

Import native path lists in arbitrary environment variables,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for imported path lists on Linux.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; mapped and unmapped list entries, opaque and ambiguous
  values, unchanged native-child values, and PATH regressions; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (43 passed, one ignored).
- Red: the same runner failed only
  `imported_path_lists_are_shown_without_changing_native_values`: the
  session showed the unconverted Linux list.
- Lists consisting entirely of absolute native paths are translated in order.
  Unmapped and dot-component entries remain as-is; lists with mixed or empty
  entries, non-Unicode data, or ambiguous semicolons are preserved. Unchanged
  native children still receive the original bytes. PATH remains separate.
- Final `bash scripts/test-focused.sh --test environment --test session --test
  invocation`: 44 passed, one ignored (unimplemented IF). Cases include nested
  mounts, URLs, unmapped entries, trailing separators and semicolon-bearing
  mount names. `timeout 120 cargo clippy --offline --all-targets -- -D warnings`
  and `git diff --check` passed.
- Only Linux was tested. Changed general path lists are not yet translated
  back for native children.
- Next: implement and test reverse translation of changed general path lists.

## Previous step: changed individual path values

Translate individual changed Windows path values for native children,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for individual changed path values on Linux.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; session-created USERPROFILE, changed unknown variables,
  unchanged and unmapped values, case collisions and native PATH regressions.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (41 passed, one ignored).
- Red: the same runner failed only the two new changed-path regressions:
  native children received Windows paths, and an ambiguous case collision
  did not stop the child.
- Changed absolute drive-rooted values, including USERPROFILE, now reach
  native children in Linux form; the session value stays unchanged. Unmapped,
  relative, non-Unicode and dot-component values remain untouched. Existing
  names use case-insensitive lookup: exact matches win and ambiguity prevents
  child startup without exposing the environment value. PATH keeps its
  dedicated conversion. Environment translation was extracted from session
  state after review.
- Final `bash scripts/test-focused.sh --test environment --test session --test
  invocation`: 43 passed, one ignored (unimplemented IF), including overlapping
  mounts and exact-case collisions. `timeout 120 cargo clippy --offline
  --all-targets -- -D warnings` and `git diff --check` passed.
- Only Linux was tested. General path lists are not implemented yet.
- Next: implement and test the specified heuristic for imported path lists.

## Previous step: individual imported path values

Import individual absolute Linux path values in arbitrary environment
variables, `specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for individual imported path values on Linux.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; unknown variables, HOME, unchanged native child values,
  paths that cannot be mapped, and non-path values; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (40 passed, one ignored).
- Red: the same runner failed only
  `individual_environment_paths_are_shown_but_native_values_are_preserved`:
  HOME and an unknown variable remained in Linux form in the session.
- Absolute, representable individual values now use the mount table for the
  session, without changing native values inherited by children. Unmapped,
  opaque and non-Unicode values remain unchanged without warnings. Symlinks
  are not followed; trailing separators are kept. Dot components are left
  unchanged to avoid changing directory and symlink semantics.
- Review added a dot-component regression, which failed before its fix. Final
  `bash scripts/test-focused.sh --test environment --test session --test
  invocation`: 41 passed, one ignored (unimplemented IF). `timeout 120 cargo
  clippy --offline --all-targets -- -D warnings` and `git diff --check` passed.
- Only Linux was tested. General path lists and translation of changed
  non-PATH values for native children are not implemented yet.
- Next: implement and test reverse translation of individual changed path
  values, including the session-created `USERPROFILE`, before path lists.

## Previous step: unrepresentable DOS PATH aliases

DOS directory represented only by an unrepresentable native PATH alias,
`specifications/06-virtual-paths-and-environment/05-environment-import.md`.
Status: **done** for startup PATH import on Linux.

- Planned checks: `bash scripts/test-focused.sh --test environment --test session
  --test invocation`; an absolute symlink whose name contains a semicolon,
  native-child PATH preservation and a visible-alias boundary case; linter.
- Baseline: `bash scripts/test-focused.sh --test environment --test session
  --test invocation` passed (39 passed, one ignored).
- Red: the same runner failed only `unrepresentable_dos_alias_keeps_dos_visible_without_changing_native_path`:
  the session PATH omitted DOS while the native child retained the alias.
- When no representable absolute PATH entry resolves to DOS, prepend its own
  translated path if available; keep the native child PATH unchanged. Tests
  cover semicolons, unmapped aliases, an additional visible alias and warnings.
- Final `bash scripts/test-focused.sh --test environment --test session --test
  invocation`: 40 passed, one ignored (unimplemented IF). `timeout 120 cargo
  clippy --offline --all-targets -- -D warnings` and `git diff --check` passed.
- `timeout 120 cargo fmt --all -- --check` failed with formatting differences
  throughout the repository, including unchanged files; no repository-wide
  reformat was performed. Only Linux was tested; other platforms remain untested.
- Next: select the next ready environment-import or program-resolution step.

## Previous step: absolute DOS PATH aliases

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
  `tests/session.rs`. `-c`, `-k` and top-level `PROGRAM` do not yet get them.
  Symbolic links in the home directory are not resolved.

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

Prompt limitations (`-c` and `-k` still use `sh`):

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
