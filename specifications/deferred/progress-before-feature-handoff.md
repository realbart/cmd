# Progress

## Selected documentation task: hierarchical feature handoff

Status: **in progress**. The user requested a short bookmark, ordered tasks
within features, explicit prerequisite subfeatures and the old progress
preserved as an archive. Preserve existing edits and don't infer completion
from historical labels. The interrupted workflow-test-script item below will
remain the next implementation item; no implementation attempt ran.

- Scope: archive this file byte-for-byte; document the feature/task handoff,
  add an ordered task list for the active workflow feature, move the known
  DOSKEY blockers into its feature specification, and replace this file with
  a short pointer. Existing feature records not yet reviewed remain in the
  archive and must not be silently treated as migrated.
- Checks: verify the archive hash matches this pre-replacement file and review
  the resulting links and diff; no code or behavior changes.
- Next action: archive the complete file, then apply the documentation changes.

## Selected foundation: bounded workflow test script

Status: **in progress**. Specifications:
`specifications/02-test-harness-and-platform-foundation/02-timeouts-and-cleanup.md`,
`specifications/02-test-harness-and-platform-foundation/04-test-isolation.md`,
and `specifications/02-test-harness-and-platform-foundation/07-unattended-agent-workflow.md`.

- Scope: add one reusable, bounded, network-disabled, read-only container test
  script for the workflow budget and its own launcher checks; register it in
  the aggregate test script. It does not execute workflow items or change the
  existing Rust test runner, command behavior, or security controls.
- Dependency: the existing workflow budget test and locally available
  `localhost/bat-ai-agent:1` image. Preserve all prior uncommitted work.
- Baseline: run `bash /home/bart/.copilot/session-state/2977af41-b91c-4e7b-9574-e1097675f6ca/files/workflow-test-baseline.sh`
  to test the existing budget and Wine comparison in the read-only container.
- Red test: in a separate disposable session directory, add tests for the
  absent script's fixed test selection, bounded execution, isolated container
  flags, argument rejection and error propagation. Run them through a
  bounded script; confirm an assertion failure caused by the absent launcher.
- Acceptance: implement in the disposable area, at most three attempts; run
  the same scripted checks and baseline, promote only after success, then
  rerun the promoted script and baseline. Record commands and outcomes.
- Baseline: `bash /home/bart/.copilot/session-state/2977af41-b91c-4e7b-9574-e1097675f6ca/files/workflow-test-baseline.sh`
  passed 4 tests on Linux.
- The isolated red test and its launcher were created but two executions were
  interrupted before producing results; red has not been established and no
  implementation attempt has begun.
- The user requested durable project-owned test scripts and a minimal progress
  bookmark. Pause this item while resolving how to preserve and reorganize the
  existing history and the ordering exceptions.

## Selected foundation: command-workflow attempt budget

Status: **done for the pure budget decision only**. Linux; one independent prerequisite for
`specifications/02-test-harness-and-platform-foundation/07-unattended-agent-workflow.md`
and `specifications/08-command-catalogue-and-utilities/13-command-flag-workflow.md`.
The promoted DOSKEY F7 item remains blocked on the missing workflow runner;
this foundation does not change command behavior or security controls.

- Scope: a pure Python decision function for whether a nonnegative integer
  count of already consumed attempts is below the specified limit of three.
  Reject invalid counts explicitly. It neither records attempts nor grants
  permission to execute: persistent state, concurrency, item status, requeue,
  isolation, protected tests and promotion remain runner prerequisites.
- Dependencies: the documented three-attempt rule; no command research or
  platform-specific behavior. Preserve all existing uncommitted changes.
- Isolation: create only new files in this session's disposable work area;
  run tests in the existing network-disabled Podman image with read-only
  mounts. Promote the two new files after passing tests and register their
  bounded test in the existing aggregate test script.
- Baseline: run `tests/test_wine_comparison.py` in the same bounded container.
  Add a focused automated test first, confirm an assertion failure for the
  absent budget decision, then implement at most three times. Test counts
  zero through three, exhaustion beyond three, and invalid input.
- Planned final checks: the focused test and existing Wine comparison test in
  the bounded container, repeated against promoted files; `git diff --check`.
  Record exact commands, results, limitations and the next action below.
- Baseline command:
  `timeout --kill-after=5s 90s podman run --rm --pull never --timeout 80 --network none --userns=keep-id --user "$(id -u):$(id -g)" --cap-drop=ALL --security-opt=no-new-privileges --tmpfs /tmp:rw,nosuid,nodev,size=128m -e HOME=/tmp -v "$PWD:/workspace:ro" --workdir /workspace --entrypoint python3 localhost/bat-ai-agent:1 -B -m unittest discover -s tests -p test_wine_comparison.py -v`.
  Result: passed, 1 test. The container runs Python, not a local model.
- Isolated red command:
  `timeout --kill-after=5s 45s podman run --rm --pull never --timeout 35 --network none --userns=keep-id --user "$(id -u):$(id -g)" --cap-drop=ALL --security-opt=no-new-privileges --tmpfs /tmp:rw,nosuid,nodev,size=128m -e HOME=/tmp -v /home/bart/.copilot/session-state/2977af41-b91c-4e7b-9574-e1097675f6ca/files/workflow-budget:/workspace:ro --workdir /workspace --entrypoint python3 localhost/bat-ai-agent:1 -B -m unittest discover -s tests -p test_workflow_attempt_budget.py -v`.
  Result: three assertion failures because the budget decision is not yet
  implemented; the test module loaded and all three tests ran.
- Accepted isolated test SHA-256:
  `ad2628feb52f7e89d721865cfe86ceabee2f8f06de22833e0507ee5a80a8b1ed`.
  Command-workflow spec SHA-256:
  `8b2b822eec3fb8080c412a1ca603b2e52086714323f0d62f545cea8f20b68612`.
- Attempt 1: the identical isolated red command passed all 3 tests; the
  baseline Wine comparison command passed again, 1 test. The accepted test hash
  was unchanged. Implementation SHA-256:
  `1777bc53123c12405f23408cea55bd193935dc7327557de99fe2fe311977c572`.
- Next action: promote the isolated files, register a bounded test, and verify
  the promoted files and existing regression without changing other work.
- Interruption: both post-promotion container test calls were interrupted;
  neither is recorded as passed. Promoted implementation and test hashes match
  the isolated versions, and `bash -n scripts/test.sh` and `git diff --check`
  passed. The item remains **in progress**, not complete.
- The user subsequently requested removal of Podman references from the
  repository. The active focused test runner depends on it for network and
  filesystem isolation; the older AI setup also depends on it and includes
  the user's modified `AI-setup/prompt.txt`. Removing or replacing those parts
  needs an explicit scope decision without discarding the user's changes or
  silently weakening isolation. Historical commands above remain evidence.
- The user clarified that Podman may remain for test isolation, but does not
  want a local model or agent used here. No Podman references or AI setup
  files were removed.
- Promoted verification:
  `timeout --kill-after=5s 90s podman run --rm --pull never --timeout 80 --network none --userns=keep-id --user "$(id -u):$(id -g)" --cap-drop=ALL --security-opt=no-new-privileges --tmpfs /tmp:rw,nosuid,nodev,size=128m -e HOME=/tmp -e PYTHONPATH=/workspace/tests -v "$PWD:/workspace:ro" --workdir /workspace --entrypoint python3 localhost/bat-ai-agent:1 -B -m unittest test_workflow_attempt_budget test_wine_comparison -v`
  passed all 4 tests, including the existing regression. The aggregate
  `scripts/test.sh` registers the new focused test with a 45-second timeout;
  its complete suite was not run.
- Review: the helper rejects negative and non-integer counts, including
  booleans, and reports exhaustion at three or more attempts. It is not
  connected to a workflow runner and does not persist or enforce a budget.
  Windows and macOS remain untested. No runner acceptance is claimed.
- Next action: select another independently verifiable runner prerequisite;
  durable, restart-safe, race-safe attempt accounting and protected execution
  remain missing. Do not start the blocked DOSKEY command item without the
  required safeguards.

Newly added specifications do not automatically take priority over existing
work; select steps using the documented priorities and dependencies.

## User clarification: CMD startup parameters

The user wants all modern `cmd.exe` startup parameters addressed early, with
most also available through `bat`. Inventory and implement individual
behaviors subject to their prerequisites and the command-flag workflow.
`bat` retains Unix-style options and existing meanings, including `-v` for
version; exact equivalents, names and exceptions remain to be decided per
parameter. This priority does not interrupt the current shared-state increment.
See `specifications/07-command-interpreter-and-batch/01-cli-and-nested-cmd.md`.

## User clarification: command implementation order

The user wants the interpreter and filesystem foundations first, optionally
one external command as a proof of concept, and then internal commands as
fully as practical before broad external-command work. `WHERE`, `DOSKEY` and
`TREE` are examples, not a selected proof; an actual `cmd.exe` file/module
route could also demonstrate the mechanism. After the internal milestone the
user will decide whether external commands should be separate projects. The
optional proof is not a blocker. Within the active scope preserve historical
tiers and prioritize frequently used eligible commands. See
`specifications/08-command-catalogue-and-utilities/README.md`.

## User clarification: MKLINK and DOSKEY priority

The user explicitly requires all built-in file-related commands, MKLINK and
DOSKEY emulation. MKLINK is therefore promoted from the general modern-command
research queue to a named high-priority built-in file command. DOSKEY follows
after the eligible internal file-command work. MKLINK creation remains blocked
until the persistent link-kind/Windows-target identity store specified in
`specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`
and `specifications/04-shared-state/01-state-files.md` exists; creating a link
without durable, verified metadata would silently violate the filesystem
contract.

## Correction: DOSKEY external command and real terminal editor

Specs: `specifications/08-command-catalogue-and-utilities/03-external-commands.md`,
`help/doskey.md` and `07-command-interpreter-and-batch/02-interactive-prompt.md`.
Status: **done**.

- DOSKEY was incorrectly registered as a builtin. It is now a loadable
  `doskey.exe` module in the DOS directory; the host exposes only the session
  state service.
- Bare `DOSKEY` is silent and successful. `DOSKEY /?` is owned by the module;
  `HELP DOSKEY` resolves that same module help.
- The previous arrow handling waited for Enter and only parsed escape bytes
  afterward. The prompt reader now enters noncanonical/no-echo mode while
  waiting for keys, redraws immediately for arrows/Home/End/Tab/editing, and
  restores termios before command execution.
- Bare `MKLINK` now displays `MKLINK /?` help, matching the supplied Windows
  observation.

## Current item: DOSKEY Windows completion and F-key behavior

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`,
Microsoft DOSKEY reference plus the user's measured terminal behavior.
Status: **done**.

- Alphabetic first-match cycling, F7 history selection, F2 template copy and
  the remaining documented DOSKEY F-key/edit modes are implemented.
- Next item: consolidate GOTO malformed forms against the recorded reference.

## Current item: GOTO malformed forms

Specs: `specifications/08-command-catalogue-and-utilities/help/goto.md`,
`specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **blocked on in-batch malformed evidence; measured subset done**.

- Recorded evidence proves `goto one two` selects `one` and outside-batch
  missing/no-label status behavior. It does not prove whether malformed
  in-batch GOTO continues or ends, so that edge remains blocked.

## Current item: CALL missing targets

Specs: `specifications/08-command-catalogue-and-utilities/help/call.md`,
Microsoft CALL reference.
Status: **done**.

- A missing non-label CALL target follows normal external lookup: emit the
  standard command-not-recognized diagnostic, set 9009, and continue the
  calling batch.
- `CALL absent` emits command-not-recognized, records 9009, and the caller
  executes the next line.

## Current item: batch $PATH parameter modifiers

Specs: Microsoft CALL reference and
`specifications/08-command-catalogue-and-utilities/help/call.md`.
Status: **done**.

- Implement `%~$PATH:n` and compound modifiers by resolving `n` through the
  session's virtual PATH, then applying `f/d/p/n/x`.
- The argument is searched in virtual PATH order. `%~$PATH:1`, `%~dp$PATH:1`
  and `%~nx$PATH:1` expand from the first regular match.

## Current item: %~z parameter size modifier

Specs: Microsoft CALL reference and
`specifications/08-command-catalogue-and-utilities/help/call.md`.
Status: **done**.

- `%~z1` expands to the native regular-file byte length. Quoted parameters are
  resolved through the same virtual filesystem as the path modifiers.
- Existing regular files expand to exact byte length; missing files expand to
  empty.

## Current item: XCOPY external module

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- The specification claimed an initial external subset, but no XCOPY module,
  marker, loader or test existed.
- `xcopy.exe` is a trusted external module. `/S`, `/E`, `/V`, `/Y`, `/Q`
  and one filename wildcard use shared enumerate/create/copy callbacks.
- `/?`, direct module recognition and `HELP XCOPY` are wired; build recovery
  restores the data-only command file.

## Current item: MOVE cross-filesystem file

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done**.

- MKLINK is promoted and blocked on its shared persistent-link prerequisite.
- Next eligible file command step: moving one regular file across filesystems
  by reusing COPY's `copy_one`, followed only by source removal after a
  successful copy.
- A Linux `/dev/shm` regression failed with the previous EXDEV diagnostic and
  now proves binary contents move while the source disappears.
- Regular-file fallback reuses COPY's `copy_one`; source removal happens only
  after a successful copy, and a removal failure reports the partial result.
- Next action: continue the next eligible internal file-command gap; MKLINK
  stays high-priority but blocked on persistent link metadata, DOSKEY follows.

## Current item: REN case-only name

Spec: `specifications/08-command-catalogue-and-utilities/help/ren.md`.
Status: **done**.

- DOS/Windows file-operation gap: a case-only rename must replace the displayed
  case without being mistaken for an existing destination collision.
- The focused case-only regression already passed on the Linux host, proving
  the existing rename path. Collision detection now explicitly recognizes a
  case variant of the same canonical source on case-insensitive hosts.
- Next action: continue the next eligible internal file-command gap.

## Current item: MKLINK hard links

Specs: `specifications/08-command-catalogue-and-utilities/help/mklink.md`,
`specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`.
Status: **done for `/H`; symbolic/junction forms blocked**.

- User-promoted MKLINK implementation starts with `/H`: an actual native hard
  link does not require Windows symbolic-link/junction type metadata.
- Planned regression: link and target share file identity and bytes, and an
  existing destination is never replaced.
- `/D`, `/J`, and default symbolic-link behavior remain blocked on the
  persistent link-kind/Windows-target store and are rejected explicitly.
- Checks: MKLINK create/error tests and command-owned help passed; strict
  Clippy and `git diff --check` passed.
- Next action: continue the next eligible internal file-command behavior; then
  implement the durable link store and remaining MKLINK forms.

## Current item: shared confirmation and DEL /P

Spec: `specifications/08-command-catalogue-and-utilities/help/del.md`.
Status: **done**.

- Build one shared command-input primitive before implementing overlapping
  `/P`, `/-Y` and `/S` confirmation policies ad hoc.
- Shared input primitive reads one bounded response from the active standard
  input and treats only `Y`/`YES` as confirmation.
- `DEL /P` prompts per explicit, wildcard or recursive file. `/Q` suppresses
  confirmation. The red test failed before dispatch; final focused checks
  cover positive, negative and quiet paths.
- Next action: reuse the shared confirmation service for COPY `/-Y` and MOVE
  `/-Y`, then continue remaining file commands.

## Current item: COPY /-Y overwrite confirmation

Spec: `specifications/08-command-catalogue-and-utilities/help/copy.md`.
Status: **done**.

- Reuse the DEL confirmation service rather than creating a COPY-specific
  stdin reader.
- `/ -Y` uses the shared confirmation service and refuses overwrite on a
  negative answer without changing the target. An affirmative answer copies
  normally, while `/Y` retains the non-interactive policy.
- The implementation covers explicit, wildcard and concatenated destinations;
  COPY's self-copy and symlink-target checks remain in the shared primitive.

## Current item: MOVE /-Y overwrite confirmation

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done**.

- Reuse the shared confirmation service for existing regular destinations.
- Negative `MOVE /-Y` leaves both files; affirmative moves into the target and
  removes the source. Wildcard destinations use the same check per file.
- `/Y`, directory targets and cross-filesystem fallback regressions remain
  unchanged.

## Current item: RD interactive recursive confirmation

Spec: `specifications/08-command-catalogue-and-utilities/help/rd.md`.
Status: **done**.

- Reuse the shared confirmation service for `RD /S` without `/Q`.
- Negative `RD /S` preserves the tree and affirmative input removes it.
  Multiple operands ask once per operand; `/S /Q` remains silent.
- Focused red/green test and existing RD regressions remain the acceptance
  gate.

## Current item: DOSKEY history recall

Specs: `specifications/07-command-interpreter-and-batch/02-interactive-prompt.md`,
`specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **history and Tab completion done**.

- DOSKEY-compatible line editing begins with per-session Up/Down history
  recall; command bytes are retained after submission and fresh sessions start
  empty.
- The test failed on raw `ESC [ A`; the new per-read raw-mode editor recalls
  Up, executes the entry, and Down restores the draft/current empty line.
- Terminal settings are restored after every line read, before commands run.
- Tab completes unique internal command names and current-directory file names;
  multiple matches extend to their case-insensitive common prefix.
- All 16 real pseudo-terminal tests pass, including terminal restoration,
  child execution and Ctrl+C.
- Next action: add the DOSKEY utility's `/HISTORY`/macro surface only after
  session history is exposed deliberately; do not conflate it with the editor.

## Current item: DOSKEY history persistence and completion hardening

Specs: `specifications/08-command-catalogue-and-utilities/help/doskey.md`,
`specifications/01-contracts-and-platform-scope/05-configuration-file.md`,
`specifications/04-shared-state/01-state-files.md`.
Status: **history persistence and quoted completion done**.

- Temporary state is the bounded history vector and completion cursor for one
  session. Persistent state is the submitted history shared by the account and
  host, stored with the existing atomic locked state protocol.
- A second process recalls prior commands through the locked persistent store.
  Quoted paths and filenames with blanks complete with balanced quotes.
- An unusable home/persistent store warns, then keeps a fully functional
  in-memory per-session history.
- The reusable persistent namespace is covered by reopen and host-separation
  tests.
- Next action: expose `DOSKEY /HISTORY` through the command/session boundary,
  then harden multiple completion matches and remaining editor keys.

## Current item: DOSKEY /HISTORY command

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **done for `/HISTORY`**.

- Expose the current session's bounded history through a command-owned
  `DOSKEY /HISTORY` page; persistent decode and line-editor state remain the
  single source of truth.
- A real terminal now submits commands, runs `DOSKEY /HISTORY`, and receives
  the session lines in order through the same state used by Up/Down.
- Runtime `DOSKEY /?` and `HELP DOSKEY` share command-owned help.
- Next action: harden completion match behavior and remaining DOSKEY utility
  options individually.

## Current item: MKLINK symbolic links and junction metadata

Specs: `specifications/08-command-catalogue-and-utilities/help/mklink.md`,
`specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`.
Status: **done on Linux for symbolic, `/D`, `/H` and `/J` creation**.

- The generic persistent namespace is now available and tested, so MKLINK can
  persist link kind and Windows target bound to the created symlink's
  dev/inode/ctime identity.
- Default file symbolic link, `/D` directory link and `/J` junction all create
  genuine native symlinks; `/H` still creates a hard link.
- Records are bound to dev/inode/ctime and validated immediately after writing.
  A replacement cannot satisfy an old record.
- Persistence or final revalidation failure reports a partial operation.
- Next action: implement consumers of tracked link kinds, then continue
  remaining file-related command gaps.

## Current item: Preserve MKLINK records on REN

Specs: `specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`,
`specifications/08-command-catalogue-and-utilities/help/ren.md`.
Status: **done**.

- A symlink rename preserves dev/inode but can change ctime. REN must rebind
  the persisted kind/target record to the new validated ctime.
- REN and wildcard REN refresh tracked ctime metadata after successful rename.
  A failure reports that the rename happened but metadata could not be updated.

## Current item: MOVE tracked symlink

Specs: `specifications/08-command-catalogue-and-utilities/help/move.md`,
`specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`.
Status: **done on the same filesystem**.

- Same-filesystem MOVE acts on a symlink itself and refreshes MKLINK metadata
  after the destination rename.
- A product-created junction moves as the link itself, retains the target, and
  refreshes its identity record to the moved ctime. Cross-filesystem symlink
  moves remain explicitly open.

## Current item: MOVE wildcard tracked symlinks

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done on the same filesystem**.

- A wildcard move selects regular files, directories and symlink entries, while
  recursive traversal is never used for a symlink.
- Wildcard MOVE now moves symlink entries without target traversal and refreshes
  tracked identity using metadata captured before each rename.

## Current item: REN wildcard symlink metadata

Spec: `specifications/08-command-catalogue-and-utilities/help/ren.md`.
Status: **done**.

- Existing wildcard substitution must include symlink entries and refresh
  tracked records after rename.
- `REN *.lnk *.alias` keeps the symlink and target, and validates the refreshed
  ctime record after the wildcard rename.

## Current item: DEL removes link itself

Spec: `specifications/06-virtual-paths-and-environment/04-filesystem-compatibility.md`,
`specifications/08-command-catalogue-and-utilities/help/del.md`.
Status: **done**.

- Explicit, wildcard, recursive and directory-operand DEL removes a symlink
  entry itself and never traverses or deletes its target.
- DEL explicit, wildcard and recursive paths remove symlink entries with
  `remove_file`; target files and descendants remain untouched.

## Current item: Completion of directory symlinks

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **done**.

- A completed symlink to a directory must receive `\`, not the file suffix.
- Tab now follows metadata only for display classification: a directory symlink
  receives `\`, and the following path component remains usable. A dangling or
  looping symlink keeps the file suffix safely.

## Current item: batch parameter path modifiers

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`,
Windows 11 observations in `10-windows-11-observations.md`.
Status: **done**.

- Batch `%~f`, `%~d`, `%~p`, `%~n`, `%~x` and combinations are resolved through
  virtual drives; `%0` retains typed spelling while `%~f0` uses the actual
  batch file's resolved Windows path, including inside `CALL :label`.
- Real batch and `CALL :label` invocations resolve `%0` through the actual
  resolved batch path, while `%~f1` and component modifiers use the current
  virtual drive. `%0` itself retains typed spelling.
- FOR and batch expansion now use one path-modifier helper; public expansion
  without drives still rejects drive resolution explicitly.

## Current item: DIR reparse-point attribute

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reparse points are a file attribute surfaced by MKLINK; implement `DIR
  /A:L` and `/A:-L` for native symlinks without duplicating metadata.
- `DIR /A:L` selects native symlinks and `/A:-L` excludes them while ordinary
  files and directories remain selectable.
- The test failed on the unsupported attribute before the focused H/D/L
  predicate extension.
- Next action: continue remaining file-command attributes and link consumers.

## Current item: PATH command extensions for batch modifiers

Spec: `specifications/07-command-interpreter-and-batch/07-program-resolution.md`.
Status: **done**.

- The PATH modifier test exposed a prerequisite: a bare `p4` does not search
  `p4.COM`, `.EXE`, `.BAT` and `.CMD`.
- Bare lookup now probes exact name and `.COM`, `.EXE`, `.BAT`, `.CMD` per
  current/PATH directory. `p4` resolves `bin/p4.bat`, `%0` stays `p4`, and
  `%~f0`/`%~dp0` use the found path.

## Current item: CALL command second expansion

Specs: `specifications/08-command-catalogue-and-utilities/help/call.md`,
`specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **done**.

- Non-label `CALL command` performs a second environment expansion after the
  normal batch pass; `CALL :label` remains on its argument-frame path.
- The red regression printed literal `%v%`; the second environment pass now
  emits `value`. Label calls retain their separate parameter-frame handling.

## Current item: CALL nesting depth

Specs: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`,
Windows 11 CALL observation.
Status: **done**.

- Windows evidence reaches 150 recursive CALL levels. The current hard-coded
  100-level cap contradicts that measured prerequisite.
- A 150-file CALL chain now reaches the final command and returns successfully.
  The stack guard remains at a bounded 256 frames.

## Current item: EXIT numeric status parsing

Spec: `specifications/08-command-catalogue-and-utilities/help/exit.md`,
Windows 11 exit-code observations.
Status: **done**.

- Windows evidence: malformed numeric text yields status 0, signed 32-bit
  overflow follows the low 32-bit value, and `/B` outside a batch ends the
  interpreter route rather than doing nothing.
- Invalid text after failure now gives 0, and `2147483648` is stored as
  `-2147483648` through EXIT `/B`.

## Current item: FOR /F command source

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done for single-quoted command source**.

- A single-quoted `/F` set is executed as a child Bat command with the session
  environment; stdout is tokenized by the existing `/F` options.
- A single-quoted source runs via child Bat, receives session environment, and
  its stdout is tokenized by the existing options. Child failure propagates.
- Double-quoted strings, backquotes, and `/F` file/command combinations remain
  separate open items.

## Current item: FOR /F string and usebackq matrix

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done**.

- Preserve the `usebackq` flag in the AST so quote kinds select command,
  literal-string or file input according to the Microsoft matrix.
- Double-quoted/default strings, single-quoted/usebackq strings, and
  backquoted/usebackq child commands all use the same tokenizer. Double-quoted
  usebackq remains a filename.

## Current item: TREE /E C# layout parity

Spec: `specifications/08-command-catalogue-and-utilities/help/tree.md`.
Source: `/home/bart/RiderProjects/bat/Tree/Program.cs`.
Status: **done**.

- Files now use the C# continuation column (`│`/`:`), directory branches
  place emoji directly after the branch, child indentation follows last/middle
  directory state, and file groups retain the C# separator line.
- Hidden directories are removed before last-branch selection, preventing a
  hidden entry from corrupting the final ornament.

## Current item: DOSKEY and TREE final spec completion

Specs: `help/doskey.md`, `help/tree.md`, Microsoft DOSKEY reference.
Status: **done**.

- DOSKEY: finish executable-scoped macros, `/MACROS:ALL|:exe`, `/INSERT`,
  `/OVERSTRIKE`, F1/F3/F4/F5/F6/F8/F9, Ctrl+arrows, ALT+F7/F10.
- TREE: classify directory symlinks as directory reparse entries and never
  recurse into them; direct validation covers `/A`, `/E` and `/A /E`.
- DOSKEY is active by default; DOSKEY.EXE only changes settings/macros/history.
  The external module owns `/?` and bare invocation is silent/successful.
- Terminal, macro-buffer, F-key, module-load, persistent-state, TREE layout and
  build-recovery suites pass. Strict Clippy and diff checks pass.

## Current item: user-observed TREE and DOSKEY corrections
Specs: `help/tree.md`, `help/doskey.md`.
Status: **blocked; previous completion claim is superseded below**.

- Resumed item: F7 popup appearance requested by the user, including a white
  first-column background on every history row and a white selected row with
  purple text. Profile: observed user screenshots; behavior under other
  terminal palettes remains unverified.
- Inspection: `src/interpreter/line_editor.rs` applies `35;47` only to the
  selected row; unselected rows have no white first column. The existing
  `prompt_f7_lists_history_and_moves_its_selection` test checks the selected
  color sequence but does not check the first column on unselected rows.
  The earlier audit therefore did not establish the requested appearance.
- The command-flag workflow requires a runner to enforce item isolation,
  protected tests, a durable three-attempt limit and safe promotion. The
  inspected `scripts/test-focused.sh` is a bounded read-only container test
  runner, not that workflow runner. Those safeguards have not been verified
  as available. The workspace also contains pre-existing uncommitted changes
  in the relevant editor and test files.
- Baseline and acceptance checks planned once the safeguards exist:
  `bash scripts/test-focused.sh --test terminal prompt_f7_ -- --nocapture`,
  including a new red PTY regression that checks the colored first column
  on selected and unselected rows, selection movement, and restoration.
  No baseline or implementation attempt was run in this iteration.
- Next action: provide or implement and validate the required isolated workflow
  runner, then resume this item with the protected red test. Preserve the
  existing worktree changes. Linux is the recorded test platform; native
  Windows, other platforms and alternative terminal palettes remain untested.
- Also reopen verification of the earlier Right/F1 correction: the existing
  PTY test can match output from earlier redraws, and the same helper currently
  handles F1 and Right before end-of-line. The prior red/green assertion below
  is not sufficient evidence for both behaviors; address it as a separate item.

- TREE `/E /F`: remove redundant vertical continuation columns. A file group
  belongs to the directory it is inside; it must not add an extra `│` for the
  current nesting prefix.
- DOSKEY F7: render a numbered popup-style history list in place, with one
  selected marker and normal Windows F7 appearance, not a permanent transcript
  that scrolls the prompt.
- DOSKEY Right/F1: after a recalled line, Right inserts the next template
  character and advances; F1 copies the character at the same template cursor.
- DOSKEY Right cursor rule: when the cursor is before end of line, Right only
  moves right and does not change or copy text; at end, it copies the next
  selected-history template character. Template selection uses the history entry
  currently recalled, not merely the newest submitted line.
- DOSKEY F7 selected-row color: emit ANSI SGR `35;47` for magenta text on a
  white background around the complete selected prefix and entry, followed by
  `0` reset; customized terminal palettes remain a terminal-dependent rendering.
- Terminal test asserts the F7 selected-row SGR and the full popup redraw suite
  passes.
- Added real-PTY regression
  `prompt_right_moves_without_editing_then_restores_recalled_template`.
- Red/green: a two-Up recalled selection now controls F1/Right template copying;
  24 prompt/DOSKEY terminal tests pass. Strict Clippy and `git diff --check`
  pass.
- DOSKEY Tab: completing a directory must insert its name only (no trailing
  backslash). Typing a backslash explicitly means “descend and complete below
  this directory” and starts a new completion cycle.
- DOSKEY Right: a cursor before end of line moves only; at end, copy the next
  character from the selected recalled history entry. Backspace/deletion does
  not discard that template.
- Audit: `cargo test --offline --locked --test terminal prompt_ -- --nocapture`
  passed 24 tests.
- Audit: `cargo test --offline --locked --test invocation tree_ -- --nocapture`
  passed 6 tests.
- Historical audit conclusion (superseded): the implemented Right, Tab, F7,
  and `/E /F` file-layout invariants match the recorded specs.

## Current item: DOSKEY per-window history isolation

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Source: user's Windows observation on 2027-01-01.
Status: **done**.

- Live Up/Down/F7 history is owned by one interactive window/process and starts
  empty.
- Persistent history storage is an archive only; it must not be loaded into a
  new window or make F7 show commands “since the beginning of time”.
- A second Bat process starts with empty live history and cannot recall the
  first process; persistent archive writes remain intact but are not loaded.

## Current item: boot-scoped hidden attribute overrides

Specs: `specifications/06-virtual-paths-and-environment/08-linux-hidden-attributes.md`,
`specifications/08-command-catalogue-and-utilities/help/attrib.md`.
Status: **done for Linux H attribute and current-boot shared state**.

- Bind `ATTRIB +H/-H` overrides to dev/inode/ctime, stored in the current
  boot's lock-protected shared state. Stale/replaced entries fall back to the
  Linux dot-name default.
- ATTRIB +H/-H supports one path/wildcard; shared identity is dev/inode/ctime.
  Two processes and command-owned help pass; stale records fall back to the
  dot-name default.

## Current item: module effective hidden metadata

Spec: `specifications/06-virtual-paths-and-environment/08-linux-hidden-attributes.md`,
`help/xcopy.md`.
Status: **done**.

- Module enumeration carries a hidden flag in addition to entry kind.
- XCOPY default/H decisions use that shared effective value, including
  non-dot entries hidden by ATTRIB.

## Current item: IF numeric overflow fallback

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done**.

- A decimal outside i128 cannot be parsed numerically, so both operands use the
  already-specified byte-string fallback.
- Huge values compare lexically in i128-overflow cases, with no wrap.

## Current item: DEL hidden attribute selection

Specs: `help/del.md`, Linux hidden-attribute spec.
Status: **done**.

- Default wildcard/recursive deletion excludes effective-hidden entries.
- `/A` includes them; `/A:H` selects hidden; `/A:-H` selects visible.
- Explicit named files remain deletable regardless of hidden attribute.
  Focused `/A:H` regression passed with both dot-name and product H state.

## Current item: wildcard hidden-entry consistency

Spec: Linux hidden-attribute spec and command help for COPY/MOVE/REN/TYPE/FOR.
Status: **done**.

- Default wildcard selection excludes effective-hidden entries across file
  operations and FOR wildcard sets; explicit names remain addressable.
- Wildcard COPY/MOVE/REN/TYPE/FOR omitted H entries; explicit TYPE still read
  the same hidden path.

## Current item: TREE effective hidden metadata

Spec: `help/tree.md`, Linux hidden-attribute spec.
Status: **done**.

- TREE keeps the hidden bit supplied by module enumeration and excludes the
  entry without relying only on a leading dot.
- TREE omitted ATTRIB +H non-dot file and directory through module metadata.

## Current item: ATTRIB display mode

Spec: `specifications/08-command-catalogue-and-utilities/help/attrib.md`.
Status: **done**.

- `ATTRIB path` displays `H`/blank for one entry or filename wildcard and uses
  the effective shared hidden value.
- Regression covers dot-name and ATTRIB-created hidden states rendering `H`.

## Current item: bare ATTRIB directory display

Spec: `specifications/08-command-catalogue-and-utilities/help/attrib.md`.
Status: **done**.

- Bare `ATTRIB` displays effective attributes for all entries in the current
  virtual directory, with status 0 for matches.
- Regression proves dot-name and visible entries render together through bare
  invocation. Named display also covers ATTRIB-created H state.
- Green:
  - `cargo test --offline --locked --test invocation bare_attrib_displays_current_directory -- --exact --nocapture`
  - `cargo test --offline --locked --test invocation attrib_ -- --nocapture`
  - `cargo clippy --offline --locked --all-targets -- -D warnings`
- Next action: continue from the command-flag workflow.

## Current item: launcher interactive shell acceptance

Spec: `specifications/03-launcher-and-processes/01-remove-daemon.md`,
`02-launch-interpreter.md`, and `03-processes-and-streams.md`.
Status: **done for the interactive bash-through-bat acceptance**.

- Verified the actual `bat` pseudo-terminal path: bash commands execute,
  standard input/output are terminals, Ctrl+C reaches and preserves the
  interpreter, and terminal settings match their original values on exit.
- `cargo test --offline --locked --test terminal prompt_runs_linux_commands_and_exits -- --exact --nocapture`: passed.
- Next action: cover the remaining process-stream acceptance, starting with
  binary-transparent output.

## Current item: process binary-transparent output

Spec: `specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done**.

- Validate the existing end-to-end pass-through test against the acceptance
  for multi-megabyte binary output, including NUL and non-UTF-8 bytes.
- `cargo test --offline --locked --test invocation redirected_streams_pass_through_unchanged -- --exact --nocapture`: passed.
- Acceptance: exact byte-for-byte output equality and relevant invocation
  regressions; test harness has a 10-second process timeout.
- The regression transmits a 4 MiB repeated 0..=255 byte sequence and asserts
  exact output equality.
- Next action: verify writer termination after its pipe reader closes.

## Current item: process closed-output-pipe termination

Spec: `specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done**.

- Validate the existing test that closes Bat's output reader after the command
  reports its PID, then requires the `yes` writer to end with SIGPIPE and be
  reaped within the harness timeout.
- `cargo test --offline --locked --test invocation closed_output_pipe_ends_the_command -- --exact --nocapture`: passed.
- Acceptance: Bat and the child writer both terminate under the 10-second test
  timeout; no new process or data path is introduced.
- The test confirms the command exits with SIGPIPE status and the writer is no
  longer running.
- Next action: verify terminal restoration after a killed child.

## Current item: process terminal restoration after child termination

Spec: `specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done**.

- Verify terminal settings are restored after normal `stty` changes, direct
  and interpreted children killed by SIGKILL, and a killed interactive shell.
- `cargo test --offline --locked --test terminal terminal_settings_are_restored_after_a_command -- --exact --nocapture`: passed.
- Acceptance: child status and original terminal flags match; test harness
  enforces 10-second deadlines.
- Original terminal settings were restored after both the direct process and
  interactive child-shell kill paths.
- Next action: verify file-backed child stdin/stdout redirection.

## Current item: process file-backed child redirection

Specs: `specifications/03-launcher-and-processes/03-processes-and-streams.md`,
`specifications/07-command-interpreter-and-batch/06-streams-and-pipelines.md`.
Status: **done for binary file stdin/stdout redirection on Linux**.

- Add a focused end-to-end regression where an external child reads binary bytes
  from `< input.bin` and writes them to `> output.bin`.
- Baseline `cargo test --offline --locked --test invocation redirected_streams_pass_through_unchanged -- --exact --nocapture`: passed.
- Focused `cargo test --offline --locked --test invocation child_file_redirections_preserve_binary_bytes -- --exact --nocapture`: passed.
- `cargo test --offline --locked --test invocation -- --nocapture`: 179 passed.
- `cargo clippy --offline --locked --all-targets -- -D warnings`: passed.
- `git diff --check`: passed.
- Acceptance: output file exactly equals the binary input; test harness applies
  a 10-second process timeout.
- Added `child_file_redirections_preserve_binary_bytes`, which verifies `cat`
  reads 64 KiB of binary input from a file and writes identical bytes to a file.
- The test-only cleanup uses an isolated target directory and overwrites its
  named files; no implementation change was needed.
- Next action: close the remaining launcher/process acceptance audit, record
  Linux/platform limits, then continue with parsing and tokenizing per order.

## Current item: launcher/process Linux acceptance audit

Specs: `specifications/03-launcher-and-processes/01-remove-daemon.md`,
`02-launch-interpreter.md`, and `03-processes-and-streams.md`.
Status: **done for the Linux acceptance covered here**.

- Run the complete bounded terminal integration suite against the combined
  shell, terminal, signal, and stream acceptance.
- `cargo test --offline --locked --test terminal -- --nocapture`: 40 passed.
- Acceptance: all terminal tests pass; keep the terminal-emulator reset policy
  as an explicit open decision and record non-Linux platforms as untested.
- Combined with the passing 179-test invocation suite and binary file-redirection
  regression, the Linux shell/terminal/stream acceptance is covered.
- Linux is the only validated platform. PowerShell, Windows and macOS remain
  untested. The spec's terminal-emulator reset policy remains an open decision;
  no blind reset was added.
- Next action: continue with the first eligible parser/tokenizer item.

## Current item: parser and expansion acceptance audit

Spec: `specifications/07-command-interpreter-and-batch/03-parser-and-expansion.md`.
Status: **done for parser/expansion behavior; session-suite blockers recorded**.

- Validate the documented parser/expansion matrix: quoted metacharacters,
  empty/undefined variables, expansion timing in blocks, delayed expansion,
  nested FOR and malformed input.
- `cargo test --offline --locked --test command_line --test expansion --test session -- --nocapture`: command_line 30/30 and expansion 11/11 passed; session 61/64 passed.
- `cargo test --offline --locked --test invocation -- --nocapture`: 179/179 passed, including block/FOR runtime integration.
- Session-suite failures are unrelated to this parser step: the inherited
  `QT_ACCESSIBILITY`/`QT_WAYLAND_RECONNECT` values leak into one environment
  assertion, and two help tests expect obsolete DEL/XCOPY headers. Inspected
  those assertions and implementations; this work changed neither file.
- Current parser/expansion behavioral tests pass. Differential reference-system
  testing remains deferred as documented.
- Next action: continue with session-state work; retain the three session-suite
  failures as known, unfixed baseline issues.

## Current item: shared-state store acceptance audit

Spec: `specifications/04-shared-state/01-state-files.md`.
Status: **done for the Linux store acceptance covered by the suite**.

- Validate the current lock-protected state-file implementation against its
  bounded isolation, atomic-update, interrupted-writer, boot-scope and
  persistent-store regressions. Do not reopen same-user/root race hardening;
  that scope was closed by user decision.
- `cargo test --offline --locked --test shared_state -- --nocapture`: 33/33 passed.
- Acceptance: all shared-state tests pass; keep SUBST blocked until its own
  mapping/collision policy is decided, as its help specification requires.
- The suite covers private directories/files, atomic concurrent updates,
  interrupted writers, old-boot isolation, persistent namespaces, and
  recovery/error paths. Cross-user access was not tested.
- SUBST remains a research draft, not an eligible implementation step: its
  spec explicitly requires decisions on mapping collisions and permissions
  before implementation.
- Next action: continue with another eligible foundational/command item; do
  not reopen closed same-user/root state-store hardening.

## Current item: hidden-state refresh on product rename

Specs: `specifications/06-virtual-paths-and-environment/08-linux-hidden-attributes.md`,
`help/ren.md`, `help/move.md`.
Status: **done**.

- REN and same-filesystem MOVE refresh any active or defaulted H record from
  the pre-rename identity to post-rename ctime.
- Hidden `old` remained hidden after REN and MOVE when queried by a fresh
  process.

## Current item: synthetic mount children in directory enumeration

Spec: `specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`.
Status: **done**.

- Deeper explicit mounts below a visible parent must be listed as synthetic
  children even when their native root is elsewhere. Latest mount/exclusion
  wins per case-folded child.
- Regression proves `C:=/`, `C:\Users=/home`, `C:\home=` exposes `Users` in
  `C:\` and omits hidden native `home`.

## Current item: TREE file-to-directory continuation

Spec: `specifications/08-command-catalogue-and-utilities/help/tree.md`.
Source: user's 2027-01-01 `/E /F` output.
Status: **done**.

- Files inside a last child directory must still show the ancestor prefix,
  followed by the branch column needed when that same directory has a child
  directory below its file group.
- Planned regression: `last-file-parent` with a file and `out/` child renders
  `│   📄 file`, `│ │`, then `│ └─📁 out`.

## Current item: DOSKEY Right template rule

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Source: user's measured Windows 10 sequence on 2027-01-01.
Status: **done**.

- Right/F1 use an independent template position equal to the current line
  length/cursor, including after typed replacement or deletion. Up changes
  that template; ordinary typing does not.
- Last submitted or recalled line is an independent template. Right/F1 copies
  by index, stops at template length, and typed/deleted bytes do not mutate it.
  Default overstrike replaces at an existing cursor position.

## Current item: XCOPY /S empty-directory distinction

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/S` must recurse only through subtrees that contain regular files.
- `/E` must create empty directories and implies recursion.
- `/S` omits fileless subtrees; `/E` creates them and implies recursion.

## Current item: XCOPY /V verification

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- Pass `/V` through to the shared COPY primitive's read-back verification for
  every regular file copied by XCOPY.
- `/V` now reaches the shared COPY `verify` parameter, preserving binary mode.
  The test proves NUL-containing bytes and absence of an EOF marker.

## Current item: XCOPY source wildcard

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- One `*`/`?` filename pattern is enumerated through shared filesystem state;
  only regular matches are copied, and `/Q`/`/V` remain active.

## Current item: XCOPY /C continuation

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/C` continues after per-file copy failures, copies later files, prints the
  successful count, and exits nonzero if any file failed.
- `/C` copies the later valid file after a collision, reports one successful
  copy, and exits 1.

## Current item: EXIT invalid quoted and oversized status

Spec: `specifications/08-command-catalogue-and-utilities/help/exit.md`.
Status: **done**.

- A quoted decimal and a decimal wider than signed 64-bit are invalid text and
  therefore produce status 0; omitted status still preserves current errorlevel.
- Quoted and >i64 decimal both returned 0 while caller continued.

## Current item: DIR /P interactive paging

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reuse terminal dimensions and the host input reader to page rendered output.
  Redirected output never prompts or changes bytes.
- A small terminal pauses per row-bound page, consumes Enter, and resumes.
  Redirected output remains unchanged.

## Current item: XCOPY explicit file with /I

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/I` copies an explicit regular file as its basename into the target
  directory. Without `/I`, destination ambiguity remains explicit and open.

## Current item: CALL quoting and redirection

Specs: `specifications/08-command-catalogue-and-utilities/help/call.md`,
Windows CALL command-text behavior.
Status: **done**.

- CALL's second expansion is reparsed by the normal parser, so quoted text and
  redirections must remain structured rather than becoming literal bytes.
- `CALL echo "x y" > out.txt` is parsed on the second pass: quotes remain data,
  redirection is applied, the pre-redirection space is preserved, and the
  caller continues.

## Current item: XCOPY omitted destination

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- Accept one source argument and use the current virtual directory as target.
- Omitted target resolves to the current virtual directory and copies the
  source directory contents there with the normal summary.

## Current item: XCOPY /I and /F

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/I` and `/F` are accepted. `/I` retains directory-target policy and `/F`
  retains full source-to-target output.

## Current item: XCOPY /L listing

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/L` runs the same regular-file selection and emits source-to-target names
  without creating directories or copying bytes.
- `/L` prints selected full paths, creates nothing and reports zero copies.

## Current item: XCOPY hidden selection

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`,
`specifications/06-virtual-paths-and-environment/08-linux-hidden-attributes.md`.
Status: **done**.

- Default XCOPY skips dot-name hidden files/directories on Linux.
- `/H` includes them and, for recursive modes, traverses hidden directories.
- Default excludes hidden files/directories; `/H` includes both and recurses
  into hidden directories.

## Current item: XCOPY /T tree-only copy

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- `/T` copies directory structure only. Combined `/E` includes fileless
  subtrees; without `/E`, only directories on file-containing branches exist.
- `/T` creates directory branches, copies no files, and reports zero files.

## Current item: XCOPY /P confirmation service

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- Add a versioned module prompt callback that reuses the host's existing
  confirm reader.
- `/P` asks for each selected regular file and skips a negative/EOF answer.
- Versioned prompt callback reuses host confirmation. YES copied the first
  match, NO skipped the second, and the summary counted one.

## Current item: XCOPY /W start wait
Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- Add a versioned wait callback to the module prompt ABI.
- `/W` prints the wait prompt and consumes one input line before source
  enumeration.
- Baseline regression:
  `cargo test --offline --locked --test invocation xcopy_w_waits_before_copying -- --exact --nocapture`
- Baseline: passed, 1 test.
- Final acceptance:
  `cargo test --offline --locked --test invocation xcopy_ -- --nocapture`
  passed, 15 tests.
- `cargo clippy --offline --locked --all-targets -- -D warnings` passed.
- `git diff --check` passed.
- No implementation or test change was needed: the versioned
  `ModuleContext.wait` callback, host `wait_for_input` bridge and XCOPY `/W`
  parse/command path already enforce the documented behavior. The existing
  bounded invocation test verifies the prompt and successful copy after input.
- Next action: continue with `/-Y` overwrite confirmation, now that `/W` is
  confirmed complete.

## Current item: XCOPY /-Y overwrite confirmation
Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done**.

- Enumerate existing destination files before each copy.
- `/Y` overwrites without asking; `/-Y` asks once for each existing target and
  skips a negative answer.
- Baseline `xcopy_minus_y_confirms_only_existing_targets` passed.
- Red: `xcopy_minus_y_detects_case_insensitive_existing_target` failed before the
  fix because existing names were compared case-sensitively.
- Fix: destination file names and source names are normalized with
  `to_ascii_lowercase()` only for existing-target detection across wildcard,
  explicit-file and recursive copy paths.
- Final:
  a source `a.txt` and destination `A.TXT` must still detect an existing
  case-insensitive target and preserve it after an N answer; `/Y` must
  overwrite the same target without prompting.
- `cargo test --offline --locked --test invocation xcopy_minus_y_ -- --nocapture`
  passed, 2 tests.
- `cargo test --offline --locked --test invocation xcopy_ -- --nocapture`
  passes the XCOPY group.
- `cargo clippy --offline --locked --all-targets -- -D warnings` passed.
- `git diff --check` passed.
- Next action: continue with the next eligible command-flag item.

## Current item: SHIFT exhausted and nested frames

Spec: `specifications/08-command-catalogue-and-utilities/help/shift.md`.
Status: **done**.

- Exhaust repeated SHIFT without underflow, retain `%*`, and prove a called
  label's shifts do not alter its caller's argument frame.
- Inner label exhausted `%0/%1/%2`; caller retained original `%1/%2/%*`.

## Current item: TYPE partial multi-input failure

Spec: `specifications/08-command-catalogue-and-utilities/help/type.md`.
Status: **done**.

- TYPE writes prior operand bytes before reporting a later missing/directory
  operand, then stops without appending later valid data.
- Valid, missing, valid operands emitted only the first bytes and error 1.

## Current item: detailed DIR /S

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reuse detailed rendering per traversed visible directory, with the same
  options/attribute filters and one header/summary per directory.
- Detailed `/S` emits each visited directory's header, filtered rows and
  summary in depth-first order.

## Current item: IF EXIST wildcard selection

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done**.

- `IF EXIST pattern` accepts one `*`/`?` filename wildcard and uses shared
  virtual enumeration; it is true when at least one visible entry matches.
- One `*`/`?` pattern matches visible files, directories and symlink entries
  through shared enumeration.

## Current item: DOSKEY Page Up/Down history navigation

Specs: `specifications/08-command-catalogue-and-utilities/help/doskey.md`,
Microsoft Learn DOSKEY (updated 2025-10-22).
Status: **done**.

- Page Up recalls the first stored command; Page Down recalls the most recent
  stored command. Leaving history restores the draft.
- A real terminal now recalls first and latest entries through Page Up/Page
  Down, without adding an execution between the navigation steps.

## Current item: DOSKEY cursor editing in canonical mode

Specs: `specifications/07-command-interpreter-and-batch/02-interactive-prompt.md`,
`specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **done**.

- Preserve the canonical terminal contract and apply received Left/Right,
  Home/End and insert edits to the completed line buffer before execution.
- A recalled command now supports Left/Right, Home/End and insertion before
  execution while the terminal remains canonical for child-process safety.

## Current item: EXIT /B outside batch

Specs: `specifications/08-command-catalogue-and-utilities/help/exit.md`,
Windows 11 exit observations.
Status: **done**.

- At `cmd /c`, `exit /b n` ends the interpreter route even when no batch frame
  exists; inside a batch it still leaves only one frame.
- The route-level regression confirms `EXIT /B 7` returns 7 and owns the rest
  of the command line, while batch-level regressions still leave one frame.

## Current item: MOVE directory success text

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done**.

- Windows evidence requires `1 dir(s) moved.` for a directory source.
- Same-filesystem directory moves now print `1 dir(s) moved.`; regular and
  symlink entries retain the file summary.

## Current item: MOVE directory across filesystems

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done on Linux without symlinks/special entries**.

- A cross-filesystem directory move validates the complete source tree before
  copying; symlinks and special entries are rejected before destination writes.
- A nested tree moves between `/tmp` and `/dev/shm`, removes its source and
  reports `1 dir(s) moved.`. A symlink is found by preflight before the
  destination directory is created.

## Current item: DEL directory operand

Spec: `specifications/08-command-catalogue-and-utilities/help/del.md`,
Windows 11 observations in that page.
Status: **done**.

- Windows evidence records directory operands as confirmation of `<path>\*`
  before deleting its direct regular-file contents; empty stdin deletes nothing.
- Negative `DEL directory` preserves direct files; affirmative removes direct
  regular files in stable order, skips subdirectories, and `/Q` is silent.
- The implementation routes through shared virtual enumeration and never
  follows directory symlinks.

## Current item: DOSKEY macros

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Source: Microsoft Learn DOSKEY (updated 2025-10-22).
Status: **done for macros, `/MACROS`, `/HISTORY` and `/MACROFILE`**.

- Implement session-local macro definition/deletion, `/MACROS`, `/HISTORY`
  alias `/H`, `/MACROFILE=<file>`, and command-line expansion with `$1`-`$9`,
  `$*`, `$T`, `$G`, `$L`, `$B` and `$$`.
- Macros expand only at column 1 and not inside batch files. Macro persistence
  is explicit through `/MACROS > file` plus `/MACROFILE=file`.
- A real terminal defines a parameterized `$T` macro, expands it with `$1` and
  `$*`, saves `/MACROS`, clears it, reloads through `/MACROFILE`, and executes
  it again.
- The parser is column-zero and command-line-only; batch execution bypasses
  macro expansion.
- Next action: cover leading-space/batch exclusions, then remaining insertion,
  size and history-editing controls.

## Current item: DOSKEY history clearing

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **done**.

- `/REINSTALL` clears in-memory editor/session history and atomically writes an
  empty persistent history.
- `/REINSTALL` clears editor/session history and replaces the persistent
  payload atomically. A new process cannot find the cleared marker.
- Storage failure reports the error while retaining the in-memory clear.

## Current item: DOSKEY list size

Spec: `specifications/08-command-catalogue-and-utilities/help/doskey.md`.
Status: **done**.

- `/LISTSIZE=<count>` changes temporary and persistent history limits together.
  The resize transaction reads and rewrites the latest locked payload.
- A size of two keeps exactly the newest two entries, including across a new
  process. Invalid, zero and oversized counts fail with no resize.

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
programs, and the top-level `-c`/`-k` interpreter routes. Executable text
without an interpreter still falls back to `sh`, which can itself change the
environment; nested sessions, batch dispatch and product module loading remain
incomplete. Select implementation steps by the existing priorities and
dependencies.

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

## Next step

Select one new small step, following `AI-setup/prompt.txt` and the user
priorities above. The shared-state file boundary from
`specifications/04-shared-state/01-state-files.md` is **closed within the scope
the user set on 2026-12-30**: do not resume hardening against changes by the
same user or root, including the "Next action" notes in the entries below.

Still open, to be taken up with the work that needs them:

- The store is not yet used by sessions (`SUBST`, file attributes).
- Persistent link metadata and the in-process fallback for an account without
  a home directory are not implemented.
- Access by another user was not tested.
- On non-Linux Unix an owned mode-000 directory is rejected; `open_current`
  is unsupported there anyway.

## Current item: startup parameter `/Q` as `bat -q`

- Selected specification:
  `specifications/07-command-interpreter-and-batch/01-cli-and-nested-cmd.md`,
  early startup-parameter milestone. Status: **done**.
- Priority: user-requested early CMD startup parameters; `/Q` has no missing
  prerequisite because the session echo state already exists.
- Scope: `-q`/`--quiet` starts a session with echo off, for the prompt, `-c`
  and `-k`; reject it with `PROGRAM`. `cmd /q` waits for a nested `cmd`.
- Evidence: Microsoft `cmd` reference (updated 2025-10-22): "/q Turns echo
  off". Wine 10.0 observation on 2026-12-30. Not verified on Windows.
- Checks: reference case `quiet`, invocation and terminal tests, failing
  first. Regression:
  `bash scripts/test-focused.sh --test invocation --test terminal --test
  reference --test session --test environment --test dos_directory`.
  Implementation in an isolated copy; at most three attempts.
- Baseline (2026-12-30, resumed iteration): `bash scripts/test-focused.sh
  --test invocation --test terminal --test reference --test session --test
  environment --test dos_directory` passed (10, 25, 23, 6, 21 (1 ignored), 12
  tests). No `quiet` test or code existed yet.
- Plan: failing tests first in `tests/invocation.rs` (`-q -c echo` prints
  `ECHO is off.`, `-q -k`, `--quiet`, `-q PROGRAM` rejected, `-q` before
  `-c`) and `tests/terminal.rs` (no prompt at a terminal). Reference case
  `tests/reference/quiet.{bat,out}` uses nested `cmd /q`, which `bat` cannot
  run yet, so `tests/reference.rs` keeps it ignored with that reason.
- Red: `bash scripts/test-focused.sh --test invocation --test terminal`
  failed for the expected reason (`-q` taken as a program:
  `cannot run the command: No such file or directory`).
- Implementation (attempt 1): `Context::quiet` in `src/interpreter/mod.rs`,
  `Session::new` starts with `echo: !quiet`, `src/bin/bat.rs` accepts `-q` /
  `--quiet` among the leading options (any order with `-m`), rejects it with
  `PROGRAM` (status 127), and `--help` documents it. One test expectation of
  mine was wrong (`-q -k echo` plus input prints two lines) and was corrected.
- Result: `bash scripts/test-focused.sh` (all tests) passed. Status: **done**.
  Wine 10.0 gives the `quiet` case's expected output
  (`bash scripts/wine-reference.sh tests/reference/quiet.bat`); other cases in
  the full wine run differ as before (streams: pipes, messages). Not verified
  on Windows. `tests/reference.rs::quiet_matches_the_recorded_cmd_output` is
  ignored until `bat` can start a nested `cmd`.
- Next action: pick the next startup parameter from
  `07-command-interpreter-and-batch/01-cli-and-nested-cmd.md` (for example
  `/S`, `/D` or `/V`) with a new item.

## Current item: inventory of the `cmd` startup parameters

- Selected specification:
  `specifications/07-command-interpreter-and-batch/01-cli-and-nested-cmd.md`,
  early startup-parameter milestone (inventory). Status: **done**.
- Why this one: `/Q` is done; every other parameter (`/S /D /A /U /T /E /F /V`)
  has a missing prerequisite (no delayed expansion, extensions switch,
  AutoRun, COLOR, completion or Unicode output yet), and the specification
  asks first for a versioned inventory with `bat` equivalents.
- Checks: documentation only (no code); regression not affected. Source:
  Microsoft `cmd` reference, updated 2025-10-22.
- Result: wrote `specifications/08-command-catalogue-and-utilities/help/cmd.md`
  (parameter table with prerequisites, proposed `bat` forms as open decisions)
  and linked it from the help README. No code or tests changed, so no test
  run was needed. Status: **done** (documentation only).
- Next action: the cheapest prerequisite is `!VAR!` delayed expansion in
  `src/expansion` (unlocks `/V`); select it as a new item with failing
  expansion tests first. The option names in `cmd.md` need the user's
  decision before implementation.

## Current item: delayed expansion `/V:ON` as `bat --delayed-expansion`

- Selected specification:
  `specifications/07-command-interpreter-and-batch/01-cli-and-nested-cmd.md`
  (early startup parameters; prerequisite for `/V`). Status: **done**.
- Scope: `--delayed-expansion[=on|off]` (default off; bare option means on;
  other values rejected; refused with `PROGRAM`) makes each command expand
  `!name!`, `!name:old=new!` and `!name:~start,length!` when it runs, after the
  percent phase. Evidence (wine 10.0 probe, not Windows-verified): unknown
  name gives empty, a lone `!` is dropped, `!!` gives empty, values inserted by
  `!` are not expanded again, `%v%` is still fixed before the command runs.
  Not covered (listed as limitations): `^!` escaping (wine's answer looked
  wrong, so not recorded), redirection targets, `SETLOCAL` and `FOR` variables.
- Checks (failing first): unit tests in `tests/expansion.rs`, invocation tests
  in `tests/invocation.rs`, reference case `tests/reference/delayed.{bat,out}`
  (needs `setlocal`; ignored in `tests/reference.rs` until `bat` has it).
  Regression: `bash scripts/test-focused.sh` (all tests). Baseline: all green
  after the `-q` step.
- Red: stub `expand_delayed` (text unchanged); `bash scripts/test-focused.sh
  --test expansion --test invocation` failed on 3 expansion and 2 invocation
  tests, for the expected reason.
- Implementation (attempt 1): `src/expansion/delayed.rs` (`expand_delayed`),
  `substitution::apply` takes the terminator (`%` or `!`),
  `src/interpreter/settings.rs` (`Settings`: `-q`, `--quiet`,
  `--delayed-expansion[=on|off]`, refusal with `PROGRAM`) replaces `quiet` in
  `Context`, `Session::delayed_expansion`, and `execute::run_command` expands
  the command text just before it runs. `--help` documents the option.
- Result: `bash scripts/test-focused.sh` (all tests) passed; status **done**.
  Reference case `delayed` matches wine 10.0 (not Windows); its Rust test is
  ignored until `bat` has `SETLOCAL`. Limitations: `^!` escaping, redirection
  targets, `FOR` variables and `SETLOCAL ENABLEDELAYEDEXPANSION` are not
  covered; an incomplete modifier such as `!v:x` drops the `!`.
- Next action: `SETLOCAL`/`ENDLOCAL` (including `ENABLEDELAYEDEXPANSION`) is
  the next prerequisite for batch use of `!`; or the next startup parameter
  from `help/cmd.md` (`/E`).

## Current item: `SETLOCAL` and `ENDLOCAL` outside batch files

- Selected specification:
  `specifications/07-command-interpreter-and-batch/05-environment-and-scopes.md`
  (acceptance: "test the documented modern CMD behavior of `SETLOCAL` outside
  batch files"). Status: **done**.
- Why: `bat` cannot run batch files yet, so only the no-effect behavior is
  reachable; scoping inside batch files waits for batch execution.
- Scope: both commands succeed, leave variables, error level and delayed
  expansion untouched (including `ENABLEDELAYEDEXPANSION` and
  `DISABLEDELAYEDEXPANSION`), at the prompt, with `-c` and `-k`.
- Evidence: Microsoft says `SETLOCAL` has no effect outside batch files (see
  05-compatibility-and-sources.md); wine 10.0 probe with `cmd /c`: variable
  set inside stays after `endlocal`, `setlocal enabledelayedexpansion` does not
  enable `!v!`, `setlocal disabledelayedexpansion` does not disable it, error
  level stays 0, `setlocal bogus` succeeds. Not verified on Windows.
- Checks (failing first): `tests/invocation.rs` and reference case
  `tests/reference/setlocal.{bat,out}` (uses nested `cmd /c`, ignored in
  `tests/reference.rs`). Regression: `bash scripts/test-focused.sh`.
- Red: `bash scripts/test-focused.sh --test invocation` failed on
  `setlocal_and_endlocal_have_no_effect_outside_batch_files` because
  `setlocal` was unknown (status 9009).
- Implementation (attempt 1): `SETLOCAL` and `ENDLOCAL` are accepted without
  effect in `src/interpreter/builtins.rs`.
- Result: `bash scripts/test-focused.sh` (all tests) passed; status **done**.
  Reference case `setlocal` matches wine 10.0 in content (CRLF only differs
  in my ad hoc diff; `reference.rs` compares by lines); its Rust test is
  ignored until `bat` can start a nested `cmd`. Not verified on Windows.
- Limitations: no scoping, no `ENABLEEXTENSIONS`/`ENABLEDELAYEDEXPANSION`
  effect, arguments are not validated (wine accepts `setlocal bogus`; Windows
  unverified). Everything inside batch files waits for batch execution.
- Next action: batch file execution is now the prerequisite for `SETLOCAL`
  scoping, `%~` and `!` in batch files; check
  `04-batch-and-flow-control.md` for the first small step, or take `/E`.

## Current item: first batch execution (`.bat`/`.cmd`, parameters, `EXIT /B`)

- Selected specification:
  `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
  and `07-program-resolution.md`. Status: **done**. Prerequisite for
  `SETLOCAL` scoping, `/E`, and `!`/`%~` in batch files.
- Scope (one small step): a command whose program word ends in `.bat` or `.cmd`
  runs that file in the same session when the file exists, whether or not it
  has execute permission (so a shebang cannot make it loop; other executable
  files stay native, per `07-program-resolution.md`); `%0`-`%9`, `%*`, `%~n`; `@` and `ECHO`
  display; `EXIT /B [n]` leaves only the batch; end of file returns; minimal
  `CALL name args` (the reference cases need it; no `:label`); a depth limit
  of our own against stack exhaustion. No labels, `GOTO`, `IF`, `FOR`, `SHIFT`,
  PATHEXT search for names without extension, `%~dp0` modifiers, `bat FILE.bat`
  direct route.
- Evidence: wine 10.0 probe (not Windows-verified), recorded in the reference
  case `tests/reference/batch.{bat,out}`; the case writes its helper batch
  files itself and uses `call`, since a direct invocation from a batch file
  does not return.
- Checks (failing first): `tests/invocation.rs` plus `tests/reference.rs`
  (the case runs at bat's prompt, so it is not ignored this time).
  Regression: `bash scripts/test-focused.sh`.
- Result: **done**. Files: `src/interpreter/batch.rs` (run, depth limit 100,
  CRLF handling), `Arguments::parse`, `programs::Missing::NotExecutable(path)`,
  `CALL` and `EXIT /B` in `builtins.rs`, `Session::{batch_depth, leave_batch}`,
  `repl::read_and_run` with a `Source`. Full `bash scripts/test-focused.sh`
  green; `batch_files_match_the_recorded_cmd_output` matches wine.
- Limitations: `EXIT /B` without a number keeps the current errorlevel per the
  documentation (wine returned 0; not tested). The echo display of commands in
  a batch file (prompt + command, when echo is on) is unverified; wine adds a
  blank line and a trailing space. `%~dp0`-style modifiers and `CALL :label`
  give an error.
  A direct `x.bat` call returns to the prompt (cmd.exe also continues, but a
  batch calling a batch without `call` should not return; not implemented).
- Next action: `SETLOCAL` scoping in batch files (un-ignore the `setlocal` and
  `delayed` reference tests), then labels/`GOTO`, `IF`, `FOR`, or `/E`.

## Current item: `SETLOCAL`/`ENDLOCAL` scoping in batch files

- Selected specification:
  `specifications/07-command-interpreter-and-batch/05-environment-and-scopes.md`.
  Status: **done**.
- Scope (one small step): `SETLOCAL` saves the variables (and the delayed
  expansion state, with `ENABLEDELAYEDEXPANSION`/`DISABLEDELAYEDEXPANSION`);
  `ENDLOCAL` restores them; a batch file that ends or leaves with `EXIT /B`
  restores what its unmatched `SETLOCAL`s saved. Outside batch files the
  commands stay no-ops. Current directory handling: decided after the wine probe.
- Checks (failing first): `tests/invocation.rs` and a new reference case
  `tests/reference/scope.{bat,out}`. Regression:
  `bash scripts/test-focused.sh`.
- Result: **done**. `src/interpreter/scope.rs` (`Session::{begin_scope,
  end_scope, end_scopes_of_batch}`), `Variables: Clone`, `setlocal` in
  `builtins.rs`, `batch.rs` ends open scopes. Reference case
  `tests/reference/scope.{bat,out}` matches wine (checked with
  `bash scripts/wine-reference.sh`); full `bash scripts/test-focused.sh` green.
  The directory case is an invocation test, because bat has no `MD` yet.
- Limitations: only the current drive's directory is restored; `ENABLEEXTENSIONS`
  has no effect; the `setlocal` and `delayed` reference tests stay ignored
  (they need a nested `cmd`). Not verified on Windows.
- Next action: labels/`GOTO` or `IF` in batch files, `MD`/`RD`, or `/E`.

## Current item: labels and `GOTO` in batch files

- Selected specification:
  `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
  ("missing/duplicate labels", "conditional flow").   Status: **done on Linux**.
- Scope (one small step): lines `:label` are skipped when run; `GOTO label`
  and `GOTO :EOF` in the running batch file (the rest of the line stops, the
  next line is the one after the label; `:EOF` ends the batch and keeps the
  error level); a missing label reports an error and ends the batch file.
  Details (case, trailing text, duplicates) follow the wine probe.
  Out of scope: `CALL :label`, `IF`, `FOR`.
- Design: `batch.rs` gets its own read loop over the file, which can move to a
  label; `GOTO` only records the request in the session, like `EXIT /B`.
- Checks (failing first): reference case `tests/reference/goto.{bat,out}`
  (run as a batch file) plus invocation tests. Regression:
  `bash scripts/test-focused.sh`.
- Result: **done**. Wine 10.0: the first label of a name wins (later duplicates
  are never reached), names match without regard to case, text after the label
  name is ignored (`goto one two`), `::` lines are comments, `GOTO :EOF` ends
  the batch and keeps the error level, a `GOTO` in a called batch stays in it,
  a `GOTO` stops the rest of its line (`&&`, `&`), and a missing label ends the
  batch file with error level 1 (wine's message differs from Windows; the
  Windows text "The system cannot find the batch label specified - NAME" is
  used and is not wine-verified). New: `src/interpreter/labels.rs`, the own read
  loop `batch::run_lines` (`read_and_run` is for the prompt only), `GOTO` in
  `builtins.rs`, `Session::{request_jump, take_jump}`. Reference case
  `tests/reference/goto.{bat,out}` matches wine; invocation test for the
  missing label; full `bash scripts/test-focused.sh` green. Not verified on Windows.
- Limitations: a label with leading blanks is treated as a label (wine did not
  find one; unverified either way, so not in the case); `CALL :label`, `GOTO`
  from inside a parenthesized block, label-name length limits are not covered.
- Next action: `IF` (needed for loops), `CALL :label`, `MD`/`RD`, or `/E`.


- Selected specification:
  `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
  ("parameters beyond nine, SHIFT").   Status: **done on Linux**.
- Scope (one small step): `SHIFT` and `SHIFT /n` (n = 0-9) change `%0`-`%9`
  of the running batch file; `%*` stays as it was (to be confirmed by wine).
  The parameters move from the call of `read_and_run` into the session, as
  one frame per running batch file. Outside batch files: decided by the probe.
- Checks (failing first): reference case `tests/reference/shift.{bat,out}`
  (run as a batch file) plus an invocation test. Regression:
  `bash scripts/test-focused.sh`.
- Result: **done**. Wine 10.0 showed: `SHIFT` also shifts `%0`; `SHIFT /n` keeps
  `%0`..`%(n-1)`; `%*` is unchanged; a called batch file has its own
  parameters; `SHIFT` outside a batch file does nothing (errorlevel 0).
  Parameters now live in `Session::arguments` (one `Arguments` per running
  batch file); `repl::read_and_run` takes `in_batch: bool` instead of a
  `Source`; `Arguments::shift`; `shift` in `builtins.rs`. Reference case
  `tests/reference/shift.{bat,out}` matches wine (checked with
  `bash scripts/wine-reference.sh`); invocation test for `%9` after two
  shifts; full `bash scripts/test-focused.sh` green. Not verified on Windows.
- Limitations: `%*` after `SHIFT` keeps the original text (as cmd does); a
  `SHIFT` with a bad option such as `/x` acts as plain `SHIFT` (unverified).
- Next action: labels/`GOTO` (needs seekable batch input), `IF`, `MD`/`RD`, or `/E`.

### Cancelled: state-file replacement during open

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **cancelled by user decision, out of scope**; only the baseline was
  run, and no code or tests changed. The existing non-blocking open followed by
  the regular-file check remains. The plan below is kept as history.
- Scope: pin the final entry without opening a device, then open only that
  verified regular file through a validated Linux procfs descriptor directory.
  Leave the existing non-Linux behavior unchanged and explicitly unresolved.
  Individual entry replacement during writes, lock and ancestor races are
  outside this increment.
- Acceptance: a deterministic interposer swaps a regular state file for a
  test-owned FIFO at the check/open boundary; the FIFO must never be opened
  for reading, and a pinned original or explicit error is acceptable. A
  missing/invalid procfs must be reported, not silently bypassed. Existing
  format, missing-file, symlink, concurrent-update and recovery tests remain
  green. All fixtures and subprocesses are disposable and time-bounded.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Add focused Linux tests and demonstrate their expected failures before
  implementation; then run the focused and final regressions, build, Clippy,
  formatting and whitespace checks.
- Baseline: the five-suite command above passed: shared_state 32/32, session
  21 passed and 1 ignored, mappings 12/12, environment 25/25, invocation 23/23.
- Next action: add deterministic tests.

### Resumption: state writes after boot-directory replacement

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **done on Linux**. A directory can be replaced after lock validation,
  including during an update callback or immediately before its rename.
- Scope: keep state-file operations associated with the existing pinned boot
  directory rather than resolving the replaceable directory pathname again.
  Exercise both replacement inside the callback and a deterministic Linux
  rename interposition. Do not claim to resolve replacement of individual
  entries, locks, ancestors, or initial directory setup.
- Acceptance: a replacement directory and its files remain unchanged; report
  replacement explicitly, including whether the original directory may already
  have been committed. Ordinary concurrent updates, format validation, and
  recovery must remain intact.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Demonstrate the new focused tests fail before implementation, then rerun the
  focused and five-suite regressions plus build, Clippy, formatting and
  whitespace checks. All tests use disposable paths and bounded subprocesses.
- Baseline: the five-suite command above passed: shared_state 29/29, session
  21 passed and 1 ignored, mappings 12/12, environment 25/25, invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 31 tests: 29 passed and both new tests failed as expected.
  The callback replacement overwrote the outside state with `BAT1new`; the
  interposed rename replaced the outside state with an unrelated temporary
  file. The latter confirms the swap occurred immediately before rename.
- First fix: state reads, temporary creation, rename and directory sync now use
  the pinned boot directory. A pre-commit replacement is reported; a detected
  post-commit replacement explicitly reports that the original was committed.
  Pre-commit errors leave and identify the temporary file rather than
  attempting a potentially unsafe name-based cleanup. The focused command
  above passed 31/31.
- Review/refactor: split staging and replacement from transaction coordination.
  Added a deterministic injected-rename-failure test proving that the
  reported temporary file remains, old state survives, and a later write
  succeeds. The focused command above passed 32/32 after refactoring.
- Final: the planned bounded five-suite command passed: shared_state 32/32,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23. The two replacement regressions and the new failure test
  passed.
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`,
  `timeout --kill-after=5s 30s rustfmt --edition 2021 --check
  src/platform/state_files.rs src/shared_state.rs tests/shared_state.rs` and
  `git diff --check` passed. Clippy retains the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Status: **this boot-directory substitution increment is addressed; the
  overall shared-state step remains in progress**. A file entry can still
  change between its regular-file check and open, including substitution of
  a device; individual entry, lock and ancestor races are not solved. A
  concurrent replacement after the final check can also go unnoticed, though
  the state-file operation remains anchored to the original directory.
  Deterministic rename tests require Linux, `cc` and dynamic interposition.
  Non-Linux Unix, macOS, Windows and cross-user behavior were not tested.
  The earlier non-Linux owned mode-000 directory regression remains open.
- Next action: investigate a safe, testable solution for individual state-file
  entry replacement and existing lock/ancestor hazards; also retain the
  non-Linux permission-repair blocker. Do not integrate the shared-state
  prototype into sessions or claim completion until its required boundaries
  are ready.

### Resumption: directory permission replacement race

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **done on Linux**. `private_directory` checks a path and later changes
  permissions by resolving it again, so a replacement symlink can change an
  unrelated directory's permissions.
- Scope: use a Linux-only, test-owned syscall interposer in a bounded subprocess
  to swap the exact disposable directory just before its permission change.
  Require an explicit error and unchanged unrelated permissions. Then operate
  on an opened, no-follow directory handle, validating ownership and identity.
  This does not claim to solve races in ancestor directories or later state
  file operations. The container has `/usr/bin/cc`; the test will compile its
  disposable interposer inside its temporary directory without network access.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Verify the focused regression fails for the observed permission change
  before implementation. Then rerun it and the same five-suite regression,
  formatting, build, Clippy and whitespace checks. If deterministic
  interception is unavailable, record that blocker; do not claim a race was
  tested from timing alone.
- Baseline: the bounded five-suite command above passed: shared_state 25/25,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 27 tests: 26 passed and the new race test failed. The
  test-owned interposer confirmed the exact directory swap immediately before
  `chmod`; the unrelated disposable directory changed from mode 0755 to 0700.
  The ordinary existing-directory permission-repair test passed.
- First fix: the focused suite passed 27/27 using a validated no-follow
  directory handle. Review revealed a coupled regression: an owned directory
  with mode 000 could previously be repaired but cannot be opened for reading.
  An additional focused test failed as expected with `Permission denied`
  (27 passed, 1 failed).
- Second fix: on Linux, open an unreadable directory with `O_PATH` and repair
  its permissions using its pinned descriptor's entry in a verified procfs
  directory. An unavailable or non-procfs `/proc/self/fd` produces an error.
  The focused suite passed 28/28, then 29/29 after adding an interposed race
  test for the mode-000 fallback. Both race tests verify the unrelated target
  retains mode 0755 and the pinned original becomes mode 0700.
- After refactoring and formatting, the planned bounded five-suite command
  passed: shared_state 29/29, session 21 passed and 1 ignored, mappings 12/12,
  environment 25/25, and invocation 23/23.
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`,
  `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`
  and `git diff --check` passed. Clippy retained the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Status: **this final-component permission race is addressed on Linux; the
  overall shared-state step remains in progress**. The Linux tests require a C
  compiler, dynamic interposition and procfs; unavailable/non-procfs error
  behavior was not separately exercised. Non-Linux Unix, macOS, Windows and
  cross-user cases were not tested. On non-Linux Unix the new read-open can
  reject an owned mode-000 directory that the previous pathname chmod repaired;
  a safe platform equivalent and native verification remain open. Ancestor
  substitutions and later pathname operations remain susceptible to races.
- Next action: investigate a safe no-read directory permission repair on other
  Unix hosts and the remaining parent-directory replacement hazards; do not
  claim cross-platform completion without native tests. Continue shared-state
  integration only when its required safety boundaries are ready.

### Resumption: replaced state directory

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **done on Linux**. A previously opened store can follow a substituted
  boot directory even when the original lock inode is moved into the
  replacement; lock identity alone does not establish directory identity.
- Scope: pin the validated boot directory while a store exists and reject a
  missing, replaced or symlinked final boot-directory path before a transaction
  and again after waiting for its lock. Focused disposable-directory tests
  cover a symlink to the moved directory and a different directory containing
  the moved original lock; neither may access or change state. This does not
  solve ancestor substitutions or replacement after validation.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Run the focused tests first against the old implementation and demonstrate
  the intended failures; then run the focused and final regression, formatter,
  build, Clippy and whitespace checks.
- Baseline: the bounded five-suite command above passed: shared_state 22/22,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 25 tests: 22 passed and the three new tests failed as
  expected. The store accepted a symlink, wrote into a different directory
  carrying the original lock, and a waiting writer also reported `accepted`
  after that replacement. The waiting case observed the FLOCK waiter via
  `/proc/locks` before replacing the directory.
- Fix: retain an open, no-follow directory handle and compare its identity
  with the final boot-directory path before opening the lock and after lock
  acquisition. Check that the retained directory is still private. This
  detects the tested stable replacements without changing the replacement
  lock's permissions.
- After the first fix,
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state`
  passed 25/25. Following test-helper refactoring and formatting, the planned
  five-suite command passed: shared_state 25/25, session 21 passed and 1
  ignored, mappings 12/12, environment 25/25, and invocation 23/23.
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`,
  `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`
  and `git diff --check` passed. Clippy retained the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Status: **this limited directory-identity safeguard is tested on Linux;
  shared state remains in progress**. A directory can still change after a
  check or during initialization; ancestor symlinks/replacements and
  pathname-based operations remain unresolved. The waiting test relies on
  `/proc/locks`; other Unix systems, macOS, Windows and cross-user behavior
  were not tested. Session integration, no-home fallback, persistent links
  and legacy migration remain open.
- Next action: address the `private_directory` permission change through a
  pathname after `symlink_metadata`: a replacement between those calls can
  change permissions on an unintended target. Design a safe, repeatable
  regression and prefer operating on a validated directory handle, without
  claiming this alone solves parent-directory races.

### Resumption: lock replaced while a writer waits

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **done**. A transaction can validate its lock, wait for that
  lock, and continue after the path has been replaced with a different lock.
- Scope: use isolated Linux processes and observable OS lock-wait evidence to
  reproduce the replacement after validation and before acquisition; require
  an explicit error and unchanged state. Revalidate the acquired lock against
  its current path before a transaction starts. Do not claim to solve
  replacement after revalidation, new-store or directory races, and do not
  extend locks to mapped-drive use.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Add a bounded focused regression; prove it fails for the intended reason
  before implementation. Then rerun the focused and five-suite checks, build,
  Clippy, formatting and whitespace checks. If actual wait observation is not
  available in the isolated runner, record the blocker rather than relying on
  timing sleeps.
- Baseline: the bounded five-suite command above passed: shared_state 21/21,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 22 tests: 21 passed and the new test failed because the
  writer reported `accepted`. The test observed the child's FLOCK waiter in
  `/proc/locks` before renaming the lock, so it did not depend on a sleep to
  place the replacement.
- Fix: each read, write and update now uses the same acquisition helper.
  Immediately after `flock` succeeds, it compares the opened lock to the
  current non-symlink path and checks that the opened file still has one link.
  On failure the file handle is dropped, releasing its lock before returning
  an error. This catches replacement during the wait, including a rename of
  the old lock that leaves it with one link.
- After the first fix,
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state`
  passed 22/22. After formatting, the planned bounded five-suite command
  passed: shared_state 22/22, session 21 passed and 1 ignored, mappings 12/12,
  environment 25/25, and invocation 23/23.
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`,
  `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`
  and `git diff --check` passed. Clippy retained the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Status: **this waiting-lock case is fixed and tested on Linux; the overall
  shared-state step remains in progress**. The test relies on Linux
  `/proc/locks`; other Unix systems, macOS, Windows and cross-user behavior
  were not tested. Replacement after the post-lock check, a newly opened
  store accepting a replacement, directory/path races, integration, no-home
  fallback, persistent links and legacy migration remain open.
- Next action: assess the remaining directory/path replacement hazards and the
  smallest safe next increment before shared-state integration. Preserve the
  user's early CMD startup-parameter priority once its prerequisites and the
  required command workflow are ready.

### Resumption: replaced lock after opening a store

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **in progress**. A previously opened store currently accepts a new
  lock file at the same path after the original is removed or replaced; two
  existing stores can consequently synchronize on different files.
- Scope: retain the lock identity observed when opening a store and refuse
  subsequent transactions if that file is missing or has been replaced. Do
  not recreate a missing lock from an existing store or alter the replacement's
  permissions. This is one incremental safeguard, not a claim that replacement
  during a transaction, new stores, or directory/path races are solved.
- Baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state --test session --test mappings --test environment --test invocation`.
  Add focused disposable-directory tests for a missing and a replaced lock,
  observe the expected failures before implementation, then run the same
  bounded regression, formatting, build, Clippy and whitespace checks.
- Baseline: the bounded five-suite command above passed: shared_state 19/19,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 21 tests: 19 passed and both new tests failed as expected.
  An existing store recreated the missing lock, and opening a replacement
  changed its mode from 0700 to 0600.
- Fix: `StateStore` retains an open handle to its original lock, so the inode
  cannot be reused while the store exists. Later transactions open without
  creating a file, compare device/inode with that handle, and reject a different
  lock before changing its permissions. Each transaction still opens a separate
  lock handle, so cloned stores retain normal thread/process locking.
- After the first fix,
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state`
  passed 21/21. The planned five-suite command then passed: shared_state 21/21,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`,
  `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`,
  and `git diff --check` passed. Clippy retained the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
  `rustfmt --edition 2021 --check src/platform.rs` did not pass because of
  pre-existing formatting in that file and `src/platform/encoding.rs`; the
  added identity helper itself needs no formatting change. Unrelated formatting
  was left untouched.
- Status: **this limited safeguard is implemented and tested on Linux; the
  overall shared-state step remains in progress**. A replacement after the
  check, including while waiting for the lock, is not prevented; a newly opened
  store can also accept a replacement. Directory/path races, integration,
  no-home fallback, persistent links, legacy migration and cross-user checks
  remain open. Other Unix systems, macOS and Windows were not tested.
- Next action: investigate a bounded regression for replacement while a
  transaction waits for the lock, including how to detect it without claiming
  to solve later directory/path races. Keep locks scoped to state transactions,
  not mapped-drive use.

### Resumption: exhausted temporary names

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **in progress**. Verify the prototype's bounded temporary-name
  exhaustion and recovery without overwriting existing files.
- Scope: use a disposable child process to occupy more candidate names than the
  documented implementation limit; confirm an explicit bounded error, intact
  committed state and colliding files, and a successful later write when the
  last candidate in its next retry window is made available. Do not change
  normal mapped-drive behavior or real user files.
- Planned baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state
  --test session --test mappings --test environment --test invocation`.
  Run the added subprocess test with the same bounded runner. If existing code
  already satisfies it, record that rather than inventing a red result or
  changing working implementation. Run formatter, build, Clippy and
  `git diff --check`.
- Baseline: the planned bounded five-suite command passed: shared_state 18/18,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Added `temporary_name_exhaustion_preserves_state_and_recovers_at_the_last_retry`
  in `tests/shared_state.rs`. A separate process stages 1024 colliding names,
  checks the reported bounded exhaustion and unchanged committed value, makes
  one test-owned name available at the end of the reported next retry window,
  and verifies a subsequent write succeeds without changing the other staged
  files. The process is bounded by the existing test helper and runner.
- `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` passed 19/19 on the existing implementation: no behavioral
  failure was found and no product code or artificial red result was added.
  After formatting and test refactoring, the planned bounded five-suite command
  passed: shared_state 19/19, session 21 passed and 1 ignored, mappings 12/12,
  environment 25/25, and invocation 23/23.
- `rustfmt --edition 2021 --check tests/shared_state.rs`, `git diff --check`,
  and `timeout --kill-after=5s 120s cargo build --offline --locked` passed.
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`
  passed with the existing `src/module_file.rs:54`
  `chunks_exact_to_as_chunks` warning.
- Status: **bounded exhaustion and recovery verified on Linux; the overall
  shared-state step remains in progress**. The test uses the count reported by
  the error to test the retry boundary; it does not independently assert that
  the numeric limit is 128. Other Unix systems, macOS, Windows and cross-user
  behavior were not tested. Session integration, no-home fallback, persistent
  links, legacy migration and path/lock replacement concerns remain open.
- Next action: address the remaining lock/directory replacement concerns with
  focused, bounded tests before session integration. Keep locks scoped to state
  transactions, not mapped-drive use.

### Resumption: interruption during a state-file write

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **in progress**. Verify the previously untested case where a writer
  actually terminates while writing its temporary file, not just while holding
  the lock before writing.
- Scope: on Linux run an isolated child with a small file-size limit and a
  larger state payload, terminate it via the OS file-size signal, and check
  that the partially written temporary file exists, the previously committed
  value remains readable, and another process can write after the lock is
  released. Do not modify real user state or mapped-drive behavior.
- Planned baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state
  --test session --test mappings --test environment --test invocation`.
  Add a bounded subprocess test and run it through the same runner. If existing
  behavior already passes, record that fact rather than manufacturing a red
  result or changing working code. Run formatter, build, Clippy and
  `git diff --check` as applicable.
- Next action: record the bounded baseline, then add the isolated test. The
  128-attempt exhaustion boundary remains a separate future check.
- Baseline: the planned bounded five-suite command passed: shared_state 17/17,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Added `interrupted_temporary_write_preserves_committed_state_and_releases_lock`
  in `tests/shared_state.rs`. A separate Linux test process receives a 4096-byte
  file-size limit, disables core dumps, and attempts a 65536-byte write. The
  test verifies termination by `SIGXFSZ`, an actual 4096-byte partial temporary
  file, preservation of the old committed value, a successful update from
  another process, and preservation of the partial file.
- `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` passed 18/18 on the existing implementation: there was no
  behavioral failure to fix, so no product code was changed and no red result
  is claimed. After formatting, the planned bounded five-suite command passed:
  shared_state 18/18, session 21 passed and 1 ignored, mappings 12/12,
  environment 25/25, and invocation 23/23.
- `rustfmt --edition 2021 --check tests/shared_state.rs`, `git diff --check`,
  and `timeout --kill-after=5s 120s cargo build --offline --locked` passed.
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`
  passed with the existing `src/module_file.rs:54`
  `chunks_exact_to_as_chunks` warning.
- Status: **mid-write interruption verified on Linux; the overall shared-state
  step remains in progress**. This tests a fatal size-limit signal before
  rename, not interruption during rename, power loss, other filesystems or
  platforms. The 128-attempt exhaustion boundary, cross-user access, session
  integration, no-home fallback, persistent links, legacy migration and
  remaining path/permission races are still open.
- Next action: verify the bounded temporary-name exhaustion behavior and
  resolve remaining lock/directory replacement concerns before integrating
  shared state into sessions. Do not lock mapped-drive use against `SUBST`
  changes.

### Resumption: lock-file identity

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **in progress**. Inspection exposed a safety prerequisite before
  further recovery tests: `open_lock` accepts a hard-linked lock and changes
  permissions by pathname, potentially changing another file's mode.
- Scope: reject a lock file with multiple hard links and avoid changing
  permissions through a path after opening the lock. Preserve normal locking
  and existing file permissions; do not extend locks to mapped-drive use.
- Planned checks: baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state
  --test session --test mappings --test environment --test invocation`.
  Add a disposable-directory regression that links the lock to a separate file,
  verifies an error and unchanged contents/mode, and show it fails before the
  fix. Run the focused suite, formatting checks, host build, Clippy and
  `git diff --check`.
- Next action: record the bounded baseline and add the focused red test. The
  previously planned actual mid-write interruption and 128-attempt boundary
  tests remain open after this one safety increment.
- Baseline: the planned bounded five-suite command passed: shared_state 15/15,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 16 tests: 15 passed and the new test failed because opening
  the hard-linked lock changed the other test file from mode 0700 to 0600.
  The files were confined to the test's disposable directory.
- First implementation attempt: reject a lock whose opened file has anything
  other than one hard link, using the Unix platform metadata helper; apply
  permissions through the already-open file rather than resolving its pathname
  again. The isolated regression checks the other link's contents and mode
  stay unchanged, and rejects both reads and writes. A second test verifies
  a normal single-link lock is still restricted to mode 0600 and usable.
- Green: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` passed 16/16 after the fix. After formatting, the planned
  bounded five-suite command passed: shared_state 17/17, session 21 passed
  and 1 ignored, mappings 12/12, environment 25/25, and invocation 23/23.
- `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`,
  `git diff --check`, and `timeout --kill-after=5s 120s cargo build --offline
  --locked` passed. `timeout --kill-after=5s 180s cargo clippy --offline
  --locked --all-targets` passed with the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Status: **this lock-file increment is verified on Linux; the overall
  shared-state step remains in progress**. This does not establish safety if
  another process replaces the lock or a parent directory after validation;
  other path-based checks remain. Tests did not exercise cross-user access,
  Windows, macOS, or other Unix hosts.
- Next action: continue the existing shared-state step in a fresh session:
  exercise actual interruption during a temporary-file write and the bounded
  128-attempt exhaustion behavior, then resolve remaining directory/lock
  replacement concerns before session integration. Keep locks scoped to state
  transactions, not operations using `SUBST` drives.

### Resumption: interrupted state writes

- Selected specification: `specifications/04-shared-state/01-state-files.md`.
  Status: **in progress**. This iteration covers recovery from an existing
  temporary-file name after PID reuse, plus independent-process concurrency
  and interrupted-update checks. It does not implement `SUBST` or change the
  behavior of file operations on a mapped drive.
- User clarification: do not hold the state lock throughout a copy merely to
  prevent another session from removing or changing a `SUBST` mapping. Keep
  shared state consistent; exact results for an ongoing copy need Windows
  reference evidence and remain unspecified.
- Planned baseline and final regression:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state
  --test session --test mappings --test environment --test invocation`.
  Add a subprocess regression that reproduces a stale temporary-name collision,
  plus bounded tests for distinct writers and a killed lock holder; demonstrate
  the collision failing before changing implementation. Then run the focused
  suite, formatter check, host build, Clippy and `git diff --check`.
- Next action: record the baseline, document the user's clarification and
  add the red regression. Preserve all prior evidence below.
- Baseline: the planned bounded five-suite command passed: shared_state 11/11,
  session 21 passed and 1 ignored, mappings 12/12, environment 25/25, and
  invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 15 tests, 14 passed and the stale-name regression failed
  as intended with `File exists (os error 17)`. Independent writer and
  killed-lock-holder tests already passed before the fix. An earlier test run
  accidentally nested the four new test functions and ran only the original
  11; this registration error was corrected before the red run.
- First implementation attempt: `create_temporary_file` retries up to 128
  exclusively created names on `AlreadyExists`, reports exhaustion or other
  I/O errors, and does not remove colliding files. A fresh subprocess with
  three colliding names now writes successfully and verifies those files remain.
- Green: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` passed 15/15. After formatting, the planned bounded five-suite
  command passed: shared_state 15/15, session 21 passed and 1 ignored,
  mappings 12/12, environment 25/25, and invocation 23/23.
- `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`,
  `git diff --check`, and `timeout --kill-after=5s 120s cargo build --offline
  --locked` passed. `timeout --kill-after=5s 180s cargo clippy --offline
  --locked --all-targets` passed with the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Verified on Linux: four separate processes made 20 total locked updates
  without loss; killing a child while its update closure held the lock left
  the old value readable and allowed another process to write. The kill occurs
  **before** temporary-file creation: interruption during file writing or
  rename is not yet tested. Stale-name collisions are simulated, not created
  by an actual PID reuse. The 128-attempt exhaustion boundary is not tested.
- Status: **this recovery increment is verified on Linux; the overall
  shared-state step remains in progress**. Windows/macOS and cross-user behavior
  were not tested. Session integration, no-home fallback, persistent links,
  legacy migration, and existing path/permission race concerns remain open.
- Next action: continue the existing shared-state step with a bounded test for
  interruption during a real temporary-file write and the exhaustion boundary,
  then assess the remaining path/permission races before session integration.
  Keep the lock limited to state-file transactions, not mapped-drive use.

### Resumption: safe boot isolation

- The previous "done on Linux" claim below was incorrect: `clear_boot_state`
  deletes every non-lock file in the host directory, including unrelated or
  unknown-version files. The test only checks that an old value disappears.
  The shared-state boundary is not yet integrated into sessions, persistent
  link state and the no-home fallback are missing, and killed-writer and
  cross-user acceptance have not been verified.
- This iteration addresses only safe boot isolation within
  `specifications/04-shared-state/01-state-files.md`: use separate per-boot
  directories and never delete old or unrelated entries on boot change;
  reserve internal lock and temporary names so callers cannot replace the lock.
  Leave old directories intact, including old-format files and unknown entries.
- Planned checks: baseline
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test shared_state
  --test session --test mappings --test environment --test invocation`;
  add focused rollover preservation, unknown-version protection and reserved
  name tests and demonstrate a behavioral failure before implementation.
  Repeat the same bounded suite after the fix, plus formatting, Clippy, host
  build and `git diff --check`.
- Next action: run and record the baseline, then add the failing tests.
- Resumption baseline: the planned bounded five-suite command passed:
  shared_state 4/4, session 21 passed and 1 ignored, mappings 12/12,
  environment 25/25, invocation 23/23.
- Red: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` ran 10 tests; five failed as intended: old and unrelated
  files were deleted, the lock and a dangling symlink could be replaced,
  unsafe boot IDs were accepted and the legacy layout was not reported.
  Five others passed, including explicit unknown-format preservation.
- An additional bounded run with 11 tests also exposed concurrent startup
  failing with `File exists`; the other five red failures remained.
- First implementation attempt: use `boot-<boot-id>` directories without
  deleting old files; reject legacy or unrecognized direct host entries;
  reserve internal names; reject unsafe boot IDs and dangling target symlinks;
  tolerate another session winning directory creation. Existing old-layout
  data is preserved, but blocks access until explicitly migrated; there is
  no automatic migration or cleanup.
- Green: `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state` passed 11/11. After formatting,
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test
  shared_state --test session --test mappings --test environment --test
  invocation` passed: shared_state 11/11, session 21 passed and 1 ignored,
  mappings 12/12, environment 25/25, invocation 23/23.
- `rustfmt --edition 2021 --check src/shared_state.rs tests/shared_state.rs`,
  `git diff --check`, and `timeout --kill-after=5s 120s cargo build --offline
  --locked` passed. `timeout --kill-after=5s 180s cargo clippy --offline
  --locked --all-targets` passed with the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Resumption status: **boot-isolation increment verified on Linux; the
  overall shared-state step remains in progress**. Previous-boot directories
  accumulate. Concurrent tests use threads, not distinct processes; killed
  writer recovery, cross-user access, actual session integration, no-home
  fallback and persistent link metadata are not verified or implemented.
  Windows, macOS and other Unix hosts were not tested.
- Next action: continue the shared-state step in a fresh session. Before
  integrating it, address remaining path/lock safety: directory and file
  checks followed by path-based operations can race with replacement,
  `open_lock` changes permissions by pathname, and temporary-file collision
  recovery after an interrupted process is untested. Add bounded,
  disposable-process regressions, including killed writers and two processes;
  preserve unknown and legacy data and avoid changing unrelated home files.

- Scope: add the host boot identity and per-user state-directory primitives,
  exclusive locks, atomic file replacement and unknown-format rejection.
  Keep boot-scoped state separate from persistent link metadata; do not implement
  `SUBST` or attribute commands in this step.
- Planned checks: add focused Rust unit/integration tests for directory
  ownership, boot identity, concurrent writes, interrupted writes and
  unknown formats. Run the bounded existing session/mappings/environment
  suites before and after; run the host build and `git diff --check`.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test mappings --test environment --test invocation` passed:
  environment 25/25, invocation 23/23, mappings 12/12, session 21 passed and
  1 ignored.
- Red: `bash scripts/test-focused.sh --test shared_state` failed at compile
  time because `bat::shared_state::StateStore` did not exist. After the first
  implementation, compile/fix checks found two local API issues and then
  passed the four shared-state tests.
- Implementation:
  added `src/shared_state.rs` with private `~/.bat/run/<host>` directories,
  `BAT1` format headers, `flock` locking, atomic create-and-rename writes,
  read-modify-write updates, boot reset, unknown-format rejection and
  symlink/ownership/mode checks. Added `open_current` host/boot discovery in
  `src/platform.rs` for Linux. `SUBST`, attributes and persistent link
  metadata remain outside this step.
- Green:
  `bash scripts/test-focused.sh --test shared_state` passed 4/4.
  `bash scripts/test-focused.sh --test shared_state --test session --test
  mappings --test environment --test invocation` passed: environment 25/25,
  invocation 23/23, mappings 12/12, session 21 passed and 1 ignored,
  shared_state 3/3 at that point (the recorded 4/4 was incorrect; the fourth
  shared-state test was added and run separately afterwards).
- `timeout --kill-after=5s 120s cargo build --offline --locked` passed.
- `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`
  passed with the existing `src/module_file.rs:54`
  `chunks_exact_to_as_chunks` warning.
- `git diff --check` passed.
- Platform/dependency limitations: Linux host/boot discovery is implemented
  and tested; other Unix boot identity is explicitly unsupported until a
  platform-specific implementation is available. Native Windows and macOS
  are untested. No external network or emulator was used.
- Historical final status: **done on Linux** (incorrect; superseded by the
  resumption status above).
- Historical next action (superseded): add the first command/flag consumer only through the
  command-flag workflow, beginning with an eligible DOS 6.22 item whose
  prerequisites are complete; or resume persistent link metadata if selected
  by the shared-state specification. Do not start commands while their
  detailed workflow prerequisites are unfinished.
- Historical next action: run the bounded baseline suites, inspect the
  platform helpers, and add the focused red test before implementation
  (superseded by the resumption next action above).

## Current item: `CALL :label` in batch files

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
("Round 2 additions"). Status: **done on Linux**.

- Windows 11: `CALL :label args` runs the label as a subroutine: `%0` is
  `:label`, `%1`... are the arguments, `exit /b n` or `goto :eof` returns to
  the line after the `CALL`; `CALL :nope` prints the missing-label text, sets
  the error level to 1 and the batch file continues. `bat` answers
  "CALL to a label is not supported yet."
- Approach: the session keeps the text of each running batch file; `CALL
  :label` runs synchronously (so `call :a & echo b` keeps its order) on a new
  cursor over that text at the label, with its own arguments and `SETLOCAL`
  scope (batch depth + 1), and returns where it was called.
- Scope: only inside a batch file. Outside one the old message stays
  (unmeasured). `%~f0` modifiers are unsupported in the expansion anyway.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  session --test reference --test expansion`; a test in `tests/invocation.rs`
  first, which must fail.
- Red: `call_a_label_runs_a_subroutine` failed because `bat` rejected label
  calls.
- Fix: retain the running batch source, run a label with its own arguments and
  `SETLOCAL` depth, and clear the call frame on return. Missing labels fail
  without leaving the batch file. `EXIT /B n` also marks a nonzero call as
  failed for `&&` and `||`.
- Green: `bash scripts/test-focused.sh --test invocation --test session
  --test reference --test expansion --test command_line` passed (command_line
  14, expansion 11, invocation 41, reference 10 plus 3 ignored, session 22
  plus 1 ignored).
- Limits: measured on Linux only; no reference fixture was added and
  repository-wide rustfmt currently reports pre-existing formatting changes.
- Next action: pick the next deviation from the Windows 11 findings (`IF`,
  `FOR`, echo-on display).

## Current item: parenthesised `IF ... ELSE` blocks

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
and `specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`
("IF"). Status: **done on Linux**.

- Windows 11 evidence: `if 1==1 (echo a) else (echo b)` runs only the true
  block; `if 1==2 (echo a) else (echo b)` runs only the false block. The
  unparenthesised `else` form is text belonging to the command and is outside
  this increment.
- Scope: implement the existing ignored continuation case in `tests/session.rs`
  for one equality condition with parenthesised true/false blocks. Do not add
  `/i`, numeric comparisons, `EXIST`, `DEFINED`, `ERRORLEVEL`, or command
  extensions in this step.
- Planned checks: establish
  `bash scripts/test-focused.sh --test session --test command_line --test reference`;
  enable the focused test and confirm it fails because `IF` is not an internal
  command, then run the same runner after the smallest implementation.
- Next action: run the bounded baseline and inspect how the structured parser
  can represent the conditional without duplicating its command syntax.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference` passed: command_line 14/14, reference
  10 passed plus 3 ignored, session 22 passed plus 1 ignored.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  an_if_block_continues_on_the_next_lines -- --exact` failed because `IF` was
  treated as an external command and commands from both blocks ran.
- Attempts: the first parser implementation exposed `else` to the normal group
  parser too late; the second allowed `else` only after a group opened by
  `IF`, and the focused test passed.
- Fix: add an `IF` AST node with a true block and optional false block, parse
  case-sensitive `left==right` conditions and multiline `ELSE` blocks, and
  execute exactly the selected node.
- Green:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 41/41, reference 10 passed plus 3 ignored, session 23/23.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
  `git diff --check` passed.
- Review: parser and executor each retain one responsibility; comparison
  parsing is represented structurally instead of reparsing command text.
  `rustfmt --check` still reports pre-existing formatting in the touched
  files; the new implementation hunks were formatted to its output.
- Limits: no external research or emulator was used; the behavior follows the
  recorded Windows 11 evidence. `/I`, numeric comparisons, `NOT`, `EXIST`,
  `DEFINED`, `ERRORLEVEL`, and command extensions are still unsupported.
- Next action: select the next small `IF` behavior or independent `FOR`
  behavior from the Windows 11 observations; do not broaden this completed
  equality-block increment.

## Current item: case-insensitive `IF /I` equality

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
and `specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`
("IF"). Status: **done on Linux**.

- Windows 11 evidence: `if "a"=="A"` is false, while `if /i "a"=="A"` is true.
- Scope: add the `/I` modifier only to the existing parenthesised
  case-sensitive equality form. Keep numeric comparisons, `NOT`, `EXIST`,
  `DEFINED`, `ERRORLEVEL`, and command extensions unsupported.
- Planned checks: run the bounded session/parser/reference regressions as
  baseline; extend the focused session test with the `/I` case and verify it
  fails before parser changes; then rerun the focused test and the same
  regression runner.
- Next action: establish the baseline and inspect the exact condition fields
  needed to carry the comparison mode.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 41/41, reference 10 passed plus 3 ignored, session 23/23.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  an_if_block_continues_on_the_next_lines -- --exact` failed because
  `if /i "a"=="A"` selected the false branch.
- Fix: carry `ignore_case` on the `IF` AST node, consume `/I` before the
  operands in the parser, and compare folded bytes when selected.
- Green:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed with the same
  totals, including a parser assertion for the `/I` shape and the
  command-level true-branch assertion.
  `timeout --kill-after=5s 180s cargo clippy --offline --locked --all-targets`
  completed with the existing `src/module_file.rs:54` warning.
  `git diff --check` passed.
- Review: the comparison mode is explicit in parsed data; the parser recognizes
  `/I` as a whole, case-insensitive modifier, and execution reuses the
  project's byte-folding helper.
- Limits: no external research or emulator was used; the behavior is based on
  the recorded Windows 11 evidence. Other `IF` operators and condition kinds
  remain unsupported.
- Next action: select the next small `IF` behavior or independent `FOR`
  behavior from the recorded observations.

## Current item: `IF ERRORLEVEL` threshold blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **done on Linux**.

- Windows 11 evidence: with error level 3, `if errorlevel 3` is true and
  `if errorlevel 4` is false.
- Scope: add the `ERRORLEVEL n` condition only to the existing parenthesised
  `IF` block syntax. Keep `NOT`, `EXIST`, `DEFINED`, comparison operators and
  unparenthesised command bodies unsupported.
- Planned checks: baseline the bounded parser/session/reference suites; add a
  focused session case and verify that it fails before parser changes; then
  rerun the focused test and the same regressions.
- Next action: run the baseline and represent the condition as parsed data,
  rather than evaluating command text during execution.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 41/41, reference 10 passed plus 3 ignored, session 23/23.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  an_if_block_continues_on_the_next_lines -- --exact` failed because
  `ERRORLEVEL` produced syntax errors and ran the block continuations.
- Fix: replace equality-specific AST fields with an `IfCondition` value.
  `ERRORLEVEL n` is parsed as a number and evaluated with the modern
  `session.status() >= n` rule; equality and `/I` use the other variant.
- Green:
  the focused test passed on the first implementation attempt. The same
  bounded focused runner passed with 89 executed tests and 3 ignored.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: condition parsing and condition execution now have one explicit
  representation instead of parallel ad-hoc fields.
- Limits: no external research or emulator was used; the behavior follows
  recorded Windows 11 evidence. `NOT`, `EXIST`, `DEFINED`, comparison
  operators and unparenthesised command bodies remain unsupported.
- Next action: select one more small `IF` condition or an independent `FOR`
  increment from the recorded observations.

## Current item: `IF NOT` condition inversion

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **done on Linux**.

- Windows 11 evidence: `if not 1==2 echo not` runs the command. DOS-era `IF`
  syntax also places `[NOT]` before the condition.
- Scope: invert only the implemented parenthesised equality and `ERRORLEVEL n`
  conditions. Keep `EXIST`, `DEFINED`, comparison operators and
  unparenthesised command bodies unsupported.
- Planned checks: baseline the bounded parser/session/reference regressions;
  add true and false `NOT` cases to the focused session/parser tests and
  verify the red state before implementation; then rerun the same checks.
- Next action: establish the baseline and add an explicit inversion flag to
  the parsed `IF` node, without duplicating condition evaluation.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 41/41, reference 10 passed plus 3 ignored, session 23/23.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  an_if_block_continues_on_the_next_lines -- --exact` failed because `NOT`
  produced syntax errors and selected incorrect branches.
- Fix: parse a case-insensitive whole-word `NOT` after optional `/I`, carry a
  `negate` flag on the `IF` node, and invert the result after normal condition
  evaluation for both equality and `ERRORLEVEL`.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner then passed with 89 executed tests and 3 ignored.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: all condition kinds still share one evaluation path; `NOT` only
  transforms its final boolean.
- Limits: no external research or emulator was used; behavior follows the
  recorded DOS/Windows evidence. `EXIST`, `DEFINED`, comparison operators and
  unparenthesised command bodies remain unsupported.
- Next action: select `EXIST`, another documented condition, or an independent
  `FOR` increment in a fresh iteration.

## Current item: `IF EXIST` path blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`.
Status: **done on Linux**.

- Windows evidence: `IF EXIST name` executes when the named file or directory
  exists; `NOT EXIST` inverts the condition.
- Scope: support one ordinary Windows path (including quoted paths and
  case-insensitive lookup) as an `IF EXIST` condition with the existing
  parenthesised block syntax. Wildcards, device rules and unparenthesised
  command bodies remain unsupported.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add a focused invocation test using a file, directory, missing path,
  case variation and `NOT`; verify it fails before implementation; then rerun
  the focused and regression suites.
- Next action: establish the baseline, then add the focused test using the
  existing scratch-directory helper.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 41/41, reference 10 passed plus 3 ignored, session 23/23.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  if_exist_checks_windows_paths -- --exact` failed because `IF EXIST` was
  parsed as unsupported syntax and produced no selected output.
- Attempts: the first implementation left the helper inside the match
  expression and failed to compile; the second moved it to module scope and
  passed the focused test.
- Fix: add an `Exists` condition variant, parse the path after `EXIST`, use
  the existing quote removal and virtual-drive lookup, and check the final
  native entry with `symlink_metadata`. Lookup errors are reported rather
  than silently treated as absence.
- Green:
  the same bounded regression runner passed: command_line 15/15, invocation
  42/42, reference 10 passed plus 3 ignored, session 23/23. The focused case
  covers a file with case variation, a quoted directory containing a space, a
  missing path and `NOT EXIST`.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: path translation is reused from `Drives`; existence checking is a
  small executor helper and does not duplicate virtual-path rules.
- Limits: no external research or emulator was used; wildcards, device rules
  and unparenthesised command bodies remain unsupported.
- Next action: select `IF DEFINED` or an independent documented `FOR`
  increment in a fresh iteration.

## Current item: `IF DEFINED` variable blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **done on Linux**.

- Windows 11 evidence: an inherited or set variable makes `IF DEFINED name`
  true, an undefined name makes it false, and `NOT DEFINED` inverts the result.
- Scope: add `DEFINED name` only to the existing parenthesised `IF` block
  syntax. Variable names are case-insensitive through `Variables`; dynamically
  supplied `%ERRORLEVEL%` counts as defined. Do not add comparison operators or
  unparenthesised command bodies.
- Planned checks: baseline parser/session/reference suites; extend the focused
  session and parser cases and verify the expected red test; implement the
  parsed condition and rerun the same bounded runner plus clippy.
- Next action: establish the baseline, then add focused true/false,
  case-insensitive and dynamic-variable cases.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 23/23.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_defined_checks_static_and_dynamic_variables -- --exact` failed because
  every `DEFINED` line was rejected as unsupported syntax.
- Fix: add a `Defined` condition variant, parse the variable name after the
  whole-word keyword and evaluate it with `Variables::get`. `NOT` continues
  to invert the common condition result.
- Green:
  the focused test passed on the first implementation attempt. The same
  bounded regression runner passed command_line 15/15, invocation 42/42,
  reference 10 plus 3 ignored, and session 24/24.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: the existing inherited-empty-variable test now also proves that an
  imported empty value is defined, and becomes undefined after `SET name=`.
- Limits: no external research or emulator was used; the behavior follows the
  recorded Windows 11 evidence. Comparison operators and unparenthesised
  command bodies remain unsupported.
- Next action: choose a documented numeric comparison or an independent `FOR`
  increment in a fresh iteration.

## Current item: `IF LSS` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: `2 lss 10` is true, `10 lss 9` is false,
  `"2" lss "10"` is a string comparison and false, while `a lss b` is true.
- Scope: implement only `LSS` in the existing parenthesised block syntax.
  Unquoted decimal or `0x` operands compare as integers when both parse;
  otherwise operands compare as bytes. Do not add `EQU`, `NEQ`, `LEQ`, `GTR`
  or `GEQ`.
- Planned checks: baseline the parser/session/reference suites; add focused
  numeric, quoted and string cases and verify the red test; implement a parsed
  `Less` condition; rerun the same bounded runner and clippy.
- Next action: establish the baseline, then add the focused parser and session
  cases.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 24/24.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_lss_compares_numbers_as_numbers_and_other_values_as_strings -- --exact`
  failed because all four `LSS` lines were rejected as syntax errors.
- Fix: parse a whole-word, case-insensitive `LSS` into a `Less` condition.
  Two unquoted decimal or `0x` operands compare as integers when both parse;
  otherwise the original byte strings compare lexically, preserving quoted
  operands as strings.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner then passed command_line 15/15, invocation 42/42,
  reference 10 plus 3 ignored, and session 25/25.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: keyword detection requires whitespace boundaries, preventing
  accidental `LSS` matches inside operands; numeric and string fallbacks share
  one condition evaluator.
- Limits: no external research or emulator was used; the behavior follows the
  four recorded Windows 11 cases. Numeric overflow boundaries and all other
  comparison operators remain unverified or unsupported.
- Next action: select another single comparison operator or an independent
  `FOR` increment in a fresh iteration.

## Current item: `IF EQU` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: `0x10 equ 16` is true; numeric comparison applies when
  both operands parse as numbers, otherwise comparison is lexical.
- Scope: implement only `EQU` with the same existing parenthesised block and
  numeric/string distinction as `LSS`. Keep `NEQ`, `LEQ`, `GTR` and `GEQ`
  unsupported.
- Planned checks: baseline the bounded parser/session/reference suites; add a
  focused session case and parser shape, verify the red test, implement and
  rerun the same runner plus clippy.
- Next action: establish the baseline, then add true hex/decimal, quoted and
  unequal cases.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 25/25.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_equ_compares_numeric_and_string_operands -- --exact` failed because all
  `EQU` cases were rejected as syntax errors.
- Attempts: the first shared-comparator implementation had an untyped unused
  value and failed to compile; the second removed that value and passed.
- Fix: replace the `Less`-specific AST variant with a `Compare` variant and
  `Comparison` enum. `LSS` and `EQU` share whole-word parsing and numeric/string
  fallback evaluation.
- Green:
  the focused test passed on the second attempt. The bounded regression runner
  passed command_line 15/15, invocation 42/42, reference 10 plus 3 ignored, and
  session 26/26.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: parser and executor now define supported operators once; `LSS` did
  not retain a separate numeric implementation.
- Limits: no external research or emulator was used; the behavior follows
  recorded Windows 11 cases. Numeric overflow and `NEQ`, `LEQ`, `GTR`, `GEQ`
  remain unsupported or unverified.
- Next action: select one more comparison operator or an independent `FOR`
  increment in a fresh iteration.

## Current item: `IF NEQ` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: numeric comparison operators parse operands numerically
  when possible and otherwise compare strings; `NEQ` is the not-equal member.
- Scope: add only `NEQ` to the shared `EQU`/`LSS` parser and evaluator. Keep
  `LEQ`, `GTR` and `GEQ` unsupported.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add numeric equal/unequal, hexadecimal and quoted-string cases,
  confirm the focused red test, implement and rerun the same suites plus
  clippy.
- Next action: establish the baseline, then add the focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 26/26.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_neq_compares_numeric_and_string_operands -- --exact` failed because all
  four `NEQ` lines were rejected as syntax errors.
- Fix: add `NotEqual` to the shared comparison enum, parser operator table and
  numeric/string evaluator. No separate condition implementation was added.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner then passed command_line 15/15, invocation 42/42,
  reference 10 plus 3 ignored, and session 27/27.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: `NEQ`, `EQU` and `LSS` now use one whole-word parser and one
  numeric/string evaluation path.
- Limits: no external research or emulator was used; the behavior extends the
  recorded numeric/string rules. `LEQ`, `GTR`, `GEQ` and overflow boundaries
  remain unsupported or unverified.
- Next action: select one more comparison operator or an independent `FOR`
  increment in a fresh iteration.

## Current item: `IF LEQ` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done on Linux**.

- Windows CMD evidence in the recorded comparison-operator set includes
  `EQU`, `LSS` and the remaining relational operators; `LEQ` means less than
  or equal under the same numeric/string rule.
- Scope: add only `LEQ` to the shared comparison parser/evaluator. Keep `GTR`
  and `GEQ` unsupported.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add equality, less-than, greater-than, quoted and hex cases; verify
  the red test; rerun the same suites plus clippy.
- Next action: establish the baseline, then add the focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 27/27.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_leq_compares_numeric_and_string_operands -- --exact` failed because all
  `LEQ` cases were rejected as syntax errors.
- Fix: add `LessOrEqual` to the shared comparison enum, parser table and
  numeric/string evaluator.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 15/15, invocation 42/42, reference 10
  plus 3 ignored, and session 28/28.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: equality, less-than and greater-than boundary results all use the
  same `<=` evaluator for both numeric and lexical fallback paths.
- Limits: no external research or emulator was used; `GTR`, `GEQ` and numeric
  overflow behavior remain unsupported or unverified.
- Next action: select `GTR`, `GEQ`, or an independent `FOR` increment in a
  fresh iteration.

## Current item: `IF GTR` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done on Linux**.

- Windows CMD evidence: relational comparison operators use numeric comparison
  when both operands parse, otherwise byte-string comparison.
- Scope: add only `GTR` to the shared comparison parser/evaluator. Keep `GEQ`
  unsupported.
- Planned checks: baseline parser/session/reference/invocation suites; add
  greater, equal, lower, quoted and hex cases; confirm the focused red test;
  implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 28/28.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_gtr_compares_numeric_and_string_operands -- --exact` failed because all
  `GTR` cases were rejected as syntax errors.
- Fix: add `Greater` to the shared comparison enum, parser table and
  numeric/string evaluator.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 15/15, invocation 42/42, reference 10
  plus 3 ignored, and session 29/29.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: greater-than shares numeric parsing and lexical fallback with every
  other implemented comparison operator.
- Limits: no external research or emulator was used. `GEQ` and numeric overflow
  behavior remain unsupported or unverified.
- Next action: select `GEQ` or an independent `FOR` increment in a fresh
  iteration.

## Current item: `IF GEQ` comparison blocks

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done on Linux**.

- Windows CMD evidence: `GEQ` means greater than or equal and uses the same
  numeric/string distinction as the other relation operators.
- Scope: add only `GEQ` to the shared comparison parser/evaluator.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add equality, greater, lower, quoted and hex cases; confirm the red
  test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add the focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 29/29.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_geq_compares_numeric_and_string_operands -- --exact` failed because all
  `GEQ` cases were rejected as syntax errors.
- Fix: add `GreaterOrEqual` to the shared comparison enum, parser table and
  numeric/string evaluator.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 15/15, invocation 42/42, reference 10
  plus 3 ignored, and session 30/30.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: all six recorded relational operators now use one parser,
  numeric-conversion rule and lexical fallback.
- Limits: no external research or emulator was used; numeric overflow behavior
  and unrecorded extensions remain unverified or unsupported.
- Next action: select the first small independent `FOR` increment or a
  separate parser/command step.

## Current item: `IF CMDEXTVERSION`

Spec: `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done on Linux**.

- Windows 11 evidence: `if cmdextversion 2` is true for command extensions
  version 2.
- Scope: expose the existing interpreter as command-extension version 2 and
  implement `IF CMDEXTVERSION n` with the same `version >= n` threshold as the
  measured Windows condition. Keep toggling command extensions and `/E` out of
  scope.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add version 2/3 and `NOT` cases plus parser shape; confirm the red
  test; implement and rerun the suites plus clippy.
- Next action: establish the baseline, then add the focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 30/30.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  if_cmdextversion_checks_the_supported_extension_version -- --exact` failed
  because all `CMDEXTVERSION` lines were rejected as syntax errors.
- Fix: add a `CmdExtVersion` condition, parse its numeric threshold, and compare
  against the named interpreter command-extension version 2.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 15/15, invocation 42/42, reference 10
  plus 3 ignored, and session 31/31.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: the version is defined once in the executor, and `NOT` uses the
  common condition inversion.
- Limits: no extension toggling or `/E` behavior is implemented; overflow and
  unrecorded threshold behavior remain unverified.
- Next action: select the first small independent `FOR` increment or another
  separately evidenced command behavior.

## Current item: simple command-line `FOR`

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: command-line `for %i in (a,b;c d) do echo %i` splits on
  blanks, commas and semicolons and substitutes `%i` case-sensitively.
  `for %i in ()` and a non-matching wildcard run nothing.
- Scope: implement the first command-line form only: one single-letter `%i`,
  literal items, one body command. Keep batch `%%i`, wildcards, parenthesised
  bodies, modifiers, `/D`, `/R`, `/L`, `/F` and nested loops unsupported.
- Planned checks: baseline the parser/session/reference/invocation suites; add
  parser and session tests for three separators, case sensitivity and empty
  set; verify the red test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline and inspect how parsed loop bodies can
  execute without reusing the prompt's percent expansion.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  15/15, invocation 42/42, reference 10 passed plus 3 ignored, session 31/31.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  simple_for_repeats_a_literal_command -- --exact` failed because `FOR` was
  treated as an external command.
- Fix: add a parsed `FOR` node with one letter variable, literal items and one
  parsed body command. Split items on blanks, commas and semicolons, then
  substitute only exact case-sensitive `%variable` bytes for each iteration.
  A loop starts at status 0, so an empty set resets the error level.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 16/16, invocation 42/42, reference 10
  plus 3 ignored, and session 32/32.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: loop state stays in the command tree rather than being reparsed from
  text. The test also proves `%I` is not substituted for `%i`, and a preceding
  exit-7 status becomes 0 after an empty loop.
- Limits: no external research or emulator was used. Batch `%%i`, wildcards,
  modifiers, grouped/compound bodies, nested loops, `/D`, `/R`, `/L` and `/F`
  remain unsupported.
- Next action: select the next small `FOR` behavior, likely a parsed grouped
  body so `&` belongs to each iteration, or a recorded batch-variable form.

## Current item: compound command-line `FOR` body

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: `for %i in (a b) do echo %i& echo z` runs both commands
  for each iteration; the `&` belongs to the loop body.
- Scope: parse the rest of the command line after `DO` as one command tree and
  execute that tree for each literal item. Keep grouped/multiline bodies,
  wildcards, batch `%%i`, modifiers and `FOR /...` unsupported.
- Planned checks: baseline parser/session/reference/invocation suites; add
  one parser shape and session test for two commands per iteration, confirm the
  red test, implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then replace the single `Command` body
  with a parsed node and reuse the existing tree execution per item.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  16/16, invocation 42/42, reference 10 passed plus 3 ignored, session 32/32.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  for_owns_the_rest_of_its_command_line -- --exact` failed because `echo z`
  ran once after both iterations.
- Attempts: the first body-tree implementation made the loop ownership correct
  but the assertion incorrectly depended on unrelated trailing-blank echo
  behavior; the second test used brackets to isolate the loop behavior and
  passed.
- Fix: store the `FOR` body as a parsed `Node`; parse the complete remainder
  after `DO`, clone and recursively substitute `%variable` in its command
  nodes, then execute the resulting tree per item.
- Green:
  the bounded regression runner passed command_line 17/17, invocation 42/42,
  reference 10 plus 3 ignored, and session 33/33.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: loop body operators now retain normal parser semantics rather than
  splitting the body again during execution.
- Limits: no external research or emulator was used. Batch `%%i`, wildcards,
  modifiers, parenthesised/multiline bodies, nested loops and `/D`, `/R`,
  `/L`, `/F` remain unsupported.
- Next action: select batch `%%i`, a grouped body, or the simplest recorded
  `FOR /L` increment.

## Current item: `FOR /L` counted loops

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: `/L` counts up or down from `(start,step,end)`;
  `(1,1,0)` runs no iterations.
- Scope: implement only command-line `FOR /L %i IN (start,step,end) DO body`
  with integer decimal values and nonzero steps. Reuse the existing command
  tree body and substitution. Keep `/D`, `/R`, `/F`, wildcard and grouped
  body behavior unchanged.
- Planned checks: baseline parser/session/reference/invocation suites; add
  ascending, descending, empty-direction and equality cases; verify the red
  focused test; implement and rerun the same suites plus clippy.
- Next action: establish the bounded baseline, then add focused parser and
  session tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  17/17, invocation 42/42, reference 10 passed plus 3 ignored, session 33/33.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test session
  for_l_counts_in_both_directions -- --exact` failed because every `/L` form
  was rejected as syntax errors.
- Fix: add `ForItems::Range { start, step, end }`, parse the three decimal
  values and reject step zero. The executor generates each value on demand
  with checked addition and runs the existing body tree per item.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 19/19, invocation 42/42, reference 10
  plus 3 ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: ranges are not pre-materialized, so a large range cannot allocate a
  matching list; checked addition stops safely at integer overflow.
- Limits: no external research or emulator was used. Hexadecimal range
  operands, zero-step behavior beyond current syntax rejection, `/D`, `/R`,
  `/F`, grouped bodies and wildcard handling remain unsupported or unverified.
- Next action: select batch `%%i`, grouped bodies, or the simplest `/D`/`/R`
  increment.

## Current item: `FOR /D` directory wildcards

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `for /d %i in (d\*)` lists directories only (`d\sub`).
- Scope: support command-line `FOR /D %i IN (pattern) DO body` for one
  case-insensitive `*`/`?` filename pattern under an existing directory.
  Preserve the typed parent prefix in output, and filter out files. Keep
  recursion, multiple patterns, `/R` and `/F` unsupported.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add files plus matching/nonmatching directories and case variation;
  confirm the red test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add an invocation test using the
  existing scratch-directory helper.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  19/19, invocation 42/42, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_d_expands_only_matching_directories -- --exact` failed because `/D` was
  rejected as syntax.
- Fix: add a `Directories(pattern)` item source. Resolve the parent through the
  session drive mapping, read it once, retain only directory entries matching
  case-insensitive `*`/`?`, sort by folded Windows-style output and execute the
  existing loop body for each.
- Green:
  the invocation test passed on the first implementation attempt. After
  correcting only parser-shape notation and two clippy findings, the bounded
  runner passed command_line 20/20, invocation 43/43, reference 10 plus 3
  ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: read and metadata errors are reported explicitly. The wildcard test
  covers `*` and `?`, case variation, a file exclusion and preservation of the
  typed `d\` prefix.
- Limits: only one pattern is accepted. Recursion, multiple patterns, `/R`,
  `/F`, batch `%%i` and modifiers remain unsupported.
- Next action: select batch `%%i`, grouped bodies, or the first `/R` behavior.

## Current item: `FOR /R` recursive file patterns

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md` and
`specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`.
Status: **done on Linux**.

- Windows 11 evidence: `for /r d ...` produces full paths under `d`.
- Scope: support `FOR /R root %i IN (pattern) DO body` with one existing root
  directory and one case-insensitive `*`/`?` file pattern. Recursively return
  only files as absolute Windows paths. Keep empty/default root, multiple
  patterns, directories, symlink traversal, `/F` and modifiers unsupported.
- Planned checks: baseline parser/session/reference/invocation suites; add
  nested matching files, a nonmatching file, a directory and parser shape;
  confirm the red test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add the focused scratch-directory
  test.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  20/20, invocation 43/43, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_r_expands_matching_files_below_a_root -- --exact` failed because `/R`
  was rejected as syntax.
- Fix: parse a `Recursive { root, pattern }` item source, resolve the root once
  through the drive map, recursively read real directories with cycle
  detection, retain matching files and format absolute Windows paths from the
  resolved root plus relative path.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  regression runner passed command_line 21/21, invocation 44/44, reference 10
  plus 3 ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: symlink directories are not followed; read, metadata and resolution
  errors are reported. Results are sorted case-insensitively.
- Limits: one explicit existing root and one pattern are required. `/F`,
  empty/default roots, multiple patterns, directories, symlinks and modifiers
  remain unsupported.
- Next action: select batch `%%i`, grouped bodies, or the first `/F` behavior.

## Current item: `FOR /F` basic file tokenization

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `/F` reads a file line-by-line; empty lines and lines
  starting with the default `;` EOL character are skipped; `tokens=`, `delims=`
  select fields.
- Scope: support one file name, default delimiters blank/tab, and explicit
  `tokens=1,2` plus `delims=,` and `tokens=*`. Keep command/string sets,
  `usebackq`, `skip=`, `eol=`, ranges, modifiers, multiple files and UTF-8
  error handling beyond explicit rejection unsupported.
- Planned checks: baseline parser/session/reference/invocation suites; add a
  file fixture with comments, blank line and CSV; verify red; implement and
  rerun the same suites plus clippy.
- Next action: establish the baseline, then add a focused invocation test and
  parser-shape assertion.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  21/21, invocation 44/44, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_tokenizes_file_lines -- --exact` failed because `/F` was rejected as
  syntax.
- Fix: add a `File { path, tokens, delimiters }` item source, parse quoted
  `tokens`/`delims` options, skip blank and leading-`;` lines, and assign the
  selected values to consecutive loop letters. Non-UTF-8 file names are
  reported explicitly; content remains byte-oriented.
- Green:
  the focused test passed after replacing unstable `slice::split_once` with a
  stable `position` implementation. The bounded regression runner passed
  command_line 22/22, invocation 45/45, reference 10 plus 3 ignored, and
  session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: command modules were split as the user requested: `for.rs`,
  `if.rs`, and one file per internal command (`cd.rs`, `set.rs`, `echo.rs`,
  `goto.rs`, etc.). `execute.rs` is now only the AST dispatcher and
  `builtins.rs` only the name dispatcher.
- Limits: one file, single token indexes and `tokens=*` are supported. Command
  and string sets, `usebackq`, `skip=`, `eol=`, ranges, modifiers and
  batch `%%i` remain unsupported.
- Next action: select batch `%%i`, grouped bodies, or the next documented `/F`
  option.

## Current item: `FOR /F skip=n`

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `skip=1` omits the first input line before tokenization.
- Scope: add `skip=<nonnegative decimal>` to the existing one-file `/F`
  implementation. It counts physical lines, including blank and comment lines.
  Keep other `/F` options unchanged.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add a parser shape and file case proving comment/blank lines count;
  confirm the red test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add focused parser and invocation
  tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  22/22, invocation 45/45, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_skip_counts_physical_lines -- --exact` failed because `skip=` was
  rejected as unsupported `/F` syntax.
- Attempts: the first implementation failed to compile because the tuple shape
  changed; the second corrected the token-letter guard and passed.
- Fix: add `skip` to the `/F` AST options, parse a nonnegative decimal count and
  skip that many physical lines before blank/EOL filtering.
- Green:
  the focused test passed on the second implementation attempt. The bounded
  runner passed command_line 23/23, invocation 46/46, reference 10 plus 3
  ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: `skip` counts blank and comment lines; the subsequent ordinary line
  filters remain unchanged. The parser rejects token-letter sequences that
  would extend past `z`/`Z`.
- Limits: command/string sets, `usebackq`, `eol=`, ranges and modifiers remain
  unsupported.
- Next action: select `eol=` or token ranges as the next `/F` increment.

## Current item: `FOR /F eol=c`

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: with `eol=b`, lines starting with `b` are skipped and
  `;` becomes ordinary content.
- Scope: add one-byte `eol=` to the existing file-based `/F` options. Default
  remains `;`; empty `eol=` is syntax-invalid. Do not add command/string sets
  or `usebackq`.
- Planned checks: baseline parser/session/reference/invocation suites; add
  parser and file tests for `eol=b`; verify red; implement and rerun the same
  suites plus clippy.
- Next action: establish the baseline, then add focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  23/23, invocation 46/46, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_uses_the_configured_eol_character -- --exact` failed because `eol=`
  was rejected as unsupported `/F` syntax.
- Fix: add the one-byte EOL character to `/F` AST options, default it to `;`,
  reject empty/multi-byte values and use it in `for.rs` line filtering.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  runner passed command_line 24/24, invocation 47/47, reference 10 plus 3
  ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: `eol=b` skips `b`-prefixed lines while `;` becomes ordinary text.
  FOR parsing stays in the command-line parser while all FOR execution remains
  in `interpreter/for.rs`.
- Limits: command/string sets, `usebackq`, token ranges and modifiers remain
  unsupported.
- Next action: select token ranges or the next separately evidenced `/F`
  option.

## Current item: `FOR /F` token ranges

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `tokens=1-3` selects the first three fields and
  assigns them to successive loop variables.
- Scope: expand ascending single ranges inside the existing comma-separated
  `tokens=` list, for example `1-3,5`. Reject descending ranges and zero.
- Planned checks: baseline parser/session/reference/invocation suites; add
  parser and file cases for `tokens=1-3`, mixed `1-3,5`, and invalid `3-1`;
  verify the red test; implement and rerun the same suites plus clippy.
- Next action: establish the baseline, then add focused tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  24/24, invocation 47/47, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_expands_token_ranges -- --exact` failed because `tokens=1-3,5` was
  rejected by the single-index parser.
- Fix: parse each comma-separated token term as one positive index or one
  ascending `start-end` range, and flatten ranges into the existing index
  list before checking loop-letter bounds.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  runner passed command_line 25/25, invocation 48/48, reference 10 plus 3
  ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: zero, descending ranges, missing endpoints and multiple dashes are
  syntax errors; mixed indexes and ranges retain their written order.
- Limits: command/string sets, `usebackq` and token modifiers remain
  unsupported.
- Next action: select the next separately evidenced `/F` option.

## Current item: `FOR /F usebackq` quoted file names

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `usebackq` with a quoted file name reads that file.
- Scope: accept `usebackq` as a file-mode option so quoted `IN ("name")` values
  are accepted. Keep backquote command sources, string/list reinterpretation
  and multiple files unsupported.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add a quoted-file parser/invocation test; verify red because the
  option is currently rejected; implement and rerun the same suites plus
  clippy.
- Next action: establish the baseline, then add focused quoted-name tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  25/25, invocation 48/48, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_usebackq_reads_a_quoted_file_name -- --exact` failed because
  `usebackq` was rejected as unsupported `/F` syntax.
- Attempts: accepting the option still failed until the file-source validator
  treated a fully quoted path with spaces as one item. The second focused run
  passed.
- Fix: accept valueless `usebackq` in file options and allow one fully quoted
  `IN (...)` path. The existing `paths::without_quotes` file reader removes the
  quotes.
- Green:
  the bounded runner passed command_line 26/26, invocation 49/49, reference 10
  plus 3 ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: this is deliberately only the quoted-file form of `usebackq`;
  backquote command sources and reinterpreted quoted strings remain outside
  scope.
- Limits: command/string sets, multiple files and backquotes remain unsupported.
- Next action: select another documented `/F` source form or a command outside
  the completed FOR file subset.

## Current item: missing file in `FOR /F`

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows 11 evidence: `/F` on `nope.txt` prints `The system cannot find the
  file nope.txt.` and sets error level 2.
- Scope: report a missing `/F` input file with that exact message and status
  2; preserve existing behavior for other read/translation errors.
- Planned checks: baseline the bounded parser/session/reference/invocation
  suites; add a focused invocation test for stderr and `%ERRORLEVEL%`; verify
  the test fails; implement in `interpreter/for.rs` and rerun the same suites
  plus clippy.
- Next action: establish the baseline, then add the missing-file regression.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  26/26, invocation 49/49, reference 10 plus 3 ignored, session 34/34.
- Red:
  `timeout --kill-after=5s 120s cargo test --offline --locked --test invocation
  for_f_reports_a_missing_file_with_status_two -- --exact` failed because the
  generic error path left `%ERRORLEVEL%` at 1.
- Fix: in `interpreter/for.rs`, handle `io::ErrorKind::NotFound` separately:
  report `The system cannot find the file {path}.`, set status 2, and mark the
  command failed. Other read errors retain the existing path.
- Green:
  the focused test passed on the first implementation attempt. The bounded
  runner passed command_line 26/26, invocation 50/50, reference 10 plus 3
  ignored, and session 34/34.
  `cargo clippy --offline --locked --all-targets` completed with the existing
  `src/module_file.rs:54` warning. `git diff --check` passed.
- Review: only `/F` file reads change; translation and unrelated I/O errors
  still report their existing messages and status 1.
- Limits: no source variants were added.
- Next action: choose another separately evidenced FOR behavior or leave the
  completed file subset here.

## Current item: shared FOR help

Spec: `specifications/08-command-catalogue-and-utilities/05-command-documentation.md`
and `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Specs require `/?` help for implemented commands and describe HELP as a
  shell utility. No runtime help registry exists yet, and `FOR /?` is parsed as
  invalid syntax.
- Scope: add one original, supported-feature-only FOR help text and route
  `FOR /?` through the shared renderer. HELP and HELP.EXE remain external.
  Do not add other command help or backquote `/F` sources.
- Planned checks: baseline parser/session/reference/invocation suites; add
  parser and direct-help regressions; verify red; implement and rerun.
- Next action: establish the baseline, then add focused help tests.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  26/26, invocation 50/50, reference 10 plus 3 ignored, session 34/34.
- Red:
  `for_help_uses_one_shared_help_source` failed because `FOR /?` produced no
  help output.
- Attempts: the first implementation compiled except for the exhaustive
  FOR-variable substitution match; a Help node now correctly has no
  substitutions. The second focused run passed.
- Fix: add `Node::Help`, parse `FOR /?` to it, and add
  `interpreter/help.rs` with a single FOR renderer.
- Green:
  the focused test proves direct `FOR /?` output. The bounded runner passed
  command_line 27/27, invocation 50/50, reference 10 plus 3 ignored, and
  session 35/35.
  `git diff --check` passed.
- Review: FOR's `/?` route shares the renderer infrastructure; HELP itself is
  not an internal command.
- Limits: only registered command `/?` routes exist. The actual HELP
  command-file loader remains blocked by the unfinished module ABI/loader;
  unknown commands and a bare HELP catalogue remain unimplemented.
- Next action: either register the next command's help in the shared module,
  or separately implement the command-file/module loader before a real
  `help.exe`.

## Current item: shared IF help

Spec: `specifications/08-command-catalogue-and-utilities/05-command-documentation.md`
and `specifications/08-command-catalogue-and-utilities/help/if.md`.
Status: **done on Linux**.

- IF behavior is implemented but `IF /?` still reaches condition parsing and
  reports a syntax error. The shared help renderer currently only registers
  FOR.
- Scope: add IF to the same help registry and parse `IF /?` as `Node::Help`.
  Keep the help limited to implemented forms and existing limitations.
- Planned checks: baseline parser/session/reference/invocation suites; add a
  parser shape and direct-help test for `IF /?`; confirm red; implement and rerun.
- Next action: establish the baseline, then add the focused help regressions.
- Baseline:
  the bounded runner passed command_line 27/27, invocation 51/51, reference 10
  plus 3 ignored, and session 35/35.
- Red:
  `if_help_uses_one_shared_help_source` failed because `IF /?` still produced
  no help.
- Fix: parse `IF /?` as `Node::Help` and add one IF help entry to
  `interpreter/help.rs`, describing only implemented parenthesised IF forms.
- Green:
  the focused test proves direct `IF /?` output. The bounded runner passed command_line 28/28, invocation
  51/51, reference 10 plus 3 ignored, and session 36/36.
  `cargo clippy` completed with the existing module_file warning and
  `git diff --check` passed.
- Review: IF and FOR `/?` routes use the same help infrastructure. CD and ECHO
  remain separate command-help work; HELP itself is external.
- Limits: no CD/ECHO help, bare HELP catalogue or real HELP command-file is
  implemented.
- Next action: add CD help from its implemented behavior, then ECHO help.

## Current item: shared CD help

Spec: `specifications/08-command-catalogue-and-utilities/help/cd.md` and
`specifications/08-command-catalogue-and-utilities/05-command-documentation.md`.
Status: **done on Linux**.

- CD/CHDIR behavior is implemented but `CD /?` is currently treated as a path.
- Scope: route `CD /?` and `CHDIR /?` to one implemented-subset-only renderer.
  Do not change directory behavior; HELP remains external.
- Planned checks: baseline parser/session/reference/invocation suites; add
  byte-equivalence tests; confirm red; implement and rerun plus clippy.
- Next action: establish the baseline, then add focused help regressions.
- Baseline:
  the bounded runner passed command_line 28/28, invocation 51/51, reference 10
  plus 3 ignored, and session 36/36.
- Red:
  `cd_help_uses_one_shared_help_source` failed because `CD /?` was treated as
  a path.
- Fix: add an early `/?` route in `interpreter/cd.rs` and register CD/CHDIR in
  the shared help module.
- Green:
  the focused test proves `CD /?` and `CHDIR /?` output equality. The bounded
  runner passed command_line 28/28, invocation 51/51, reference 10 plus 3
  ignored, and session 37/37. Clippy completed with the existing module_file
  warning and `git diff --check` passed.
- Review: normal CD behavior is unchanged; the help branch runs before status
  reset or path translation.
- Limits: drive/path error details and full remembered-directory testing
  remain open.
- Next action: add ECHO help.

## Current item: shared ECHO help

Spec: `specifications/08-command-catalogue-and-utilities/help/echo.md`.
Status: **done on Linux**.

- ECHO behavior is implemented but `ECHO /?` currently prints `/ ?` as text.
- Scope: route `ECHO /?` through one implemented-subset-only renderer. Preserve
  all other ECHO text/state behavior; HELP remains external.
- Planned checks: baseline parser/session/reference/invocation suites; add
  byte-equivalence tests and confirm red; implement and rerun plus clippy.
- Next action: establish the baseline, then add focused help regressions.
- Baseline:
  the bounded runner passed command_line 28/28, invocation 51/51, reference 10
  plus 3 ignored, and session 37/37.
- Red:
  `echo_help_uses_one_shared_help_source` failed because direct `ECHO /?`
  printed `/?` as ordinary text.
- Fix: add an early exact `/?` branch in `interpreter/echo.rs` and register
  ECHO in the shared help module.
- Green:
  the focused test proves direct `ECHO /?` output. The bounded runner passed command_line 28/28, invocation
  51/51, reference 10 plus 3 ignored, and session 38/38.
  Clippy completed with the existing module_file warning and
  `git diff --check` passed.
- Review: ordinary ECHO text and state switching are unchanged because the
  help check is exact and runs before the existing separator handling.
- Limits: detailed trailing-space/separator compatibility and a reference
  fixture remain open.
- Next action: apply the same help pattern to SET.

## Current item: shared SET help

Spec: `specifications/08-command-catalogue-and-utilities/help/set.md`.
Status: **done on Linux**.

- SET behavior is implemented but `SET /?` enters the generic unsupported
  `/A`/`/P` branch.
- Scope: route exact `SET /?` through the shared implemented-subset-only
  renderer. Preserve the unsupported messages for `/A` and `/P`; HELP SET
  remains external.
- Planned checks: baseline parser/session/reference/invocation suites; add
  byte-equivalence tests; confirm red; implement and rerun plus clippy.
- Next action: establish the baseline, then add focused help regressions.
- Baseline:
  the bounded runner passed command_line 28/28, invocation 51/51, reference 10
  plus 3 ignored, and session 38/38.
- Red:
  `set_help_uses_one_shared_help_source` failed because `SET /?` entered the
  generic unsupported-option branch.
- Fix: add an exact `/?` branch in `interpreter/set.rs` and register SET in the
  shared help renderer. Existing `/A` and `/P` rejection remains.
- Green:
  the focused test proves direct `SET /?` output and verifies `/A` still
  reports its unsupported message. A separate test asserts HELP is external.
  The bounded runner
  passed command_line 28/28, invocation 51/51, reference 10 plus 3 ignored,
  and session 39/39.
  Clippy completed with the existing module_file warning and
  `git diff --check` passed.
- Review: normal SET assignment/list/delete paths are unchanged.
- Limits: `/A`, `/P`, exact listing order, trailing-space compatibility and
  the external HELP command remain open.
- Next action: add EXIT help.

## Current item: shared EXIT help

Spec: `specifications/08-command-catalogue-and-utilities/help/exit.md`.
Status: **done on Linux**.

- EXIT behavior is implemented but `EXIT /?` currently ends the session.
- Scope: route exact `EXIT /?` through the shared renderer before any `/B` or
  status/end processing. HELP EXIT remains external.
- Planned checks: baseline parser/session/reference/invocation suites; add a
  direct-help test that proves the session continues, confirm red, implement
  and rerun.
- Next action: establish the baseline, then add the focused help regression.
- Baseline:
  the bounded runner passed command_line 28/28, invocation 51/51, reference 10
  plus 3 ignored, and session 39/39.
- Red:
  the test first exposed a test type error, then the corrected test failed
  because `EXIT /?` ended the session before producing help.
- Fix: make `exit::run` return `io::Result`, handle exact `/?` before `/B` or
  status parsing, and register EXIT in the shared help module.
- Green:
  the focused test proves help is printed and the next command runs. The
  bounded runner passed command_line 28/28, invocation 51/51, reference 10
  plus 3 ignored, and session 41/41. Clippy completed with the existing
  module_file warning; `git diff --check` and command-module rustfmt passed.
- Limits: malformed/overflowing statuses and `/B` outside batch remain open;
  HELP EXIT remains external.
- Next action: select the next command help item, likely SETLOCAL.

## Current item: external HELP command file

Spec: `specifications/08-command-catalogue-and-utilities/help/help.md` and
`specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`.
Status: **in progress as the single external proof-of-concept**.

- HELP is the selected external command proof-of-concept, not a builtin or an
  architectural exception. Shared `/?` rendering exists, but `HELP command`
  and `HELP.EXE command` must use a real command file.
- The repository only recognizes the single cmd module. There is no generic
  loader, versioned session/stream ABI, module invocation bridge or external
  module registration. `src/module_interface.rs` is cmd-specific and its
  execute symbol takes no context or arguments.
- No implementation attempt was made because pretending HELP is builtin would
  contradict `help/help.md` and the native-module architecture.
- Relevant tests remain green: `help_utility_is_not_an_internal_command`
  confirms HELP and HELP.EXE are external/unrecognized for now.
- Scope: complete the minimum generic module interface needed by this proof:
  on-disk HELP marker/execute symbol, versioned C context with arguments and a
  help-render callback, external dispatch, and HELP.EXE behavior.
- Next action: add the failing external invocation test, then update the module
  interface and build/loader dispatch.
- Workflow correction: functional discussions begin with the specification.
  Changing a completed specification creates explicit implementation and test
  tasks; code follows the resulting red test, not the reverse.
- Unix module dispatch rejects HELP modules with any execute permission bit.
  Such a file follows native execution instead, reserving the in-process route
  for installed non-executable command data.

## Current item: shared CALL help

Spec: `specifications/08-command-catalogue-and-utilities/help/call.md`.
Status: **done**.

- Specification delta: CALL is listed by bare HELP as an available internal
  command, but it has no `CALL /?` or `HELP CALL` page yet.
- Task: derive one implemented-subset help page, verify direct and external
  routes are byte-identical, then register CALL in the shared help source.
- Acceptance: the new focused test fails before registration and passes after;
  affected session and invocation regressions remain green.
- Red: `call_help_uses_one_shared_help_source` failed because `CALL /?`
  executed `/?` as command text and produced no registered help.
- Fix: route `CALL /?` to the shared renderer and register the implemented CALL
  subset there.
- Green: the focused test, session suite (44/44) and invocation suite (51/51)
  pass. `CALL /?` and `HELP CALL` are byte-identical.
- Next action: select the next command listed by bare HELP that still lacks a
  registered detailed page, beginning with ENDLOCAL or SETLOCAL.

## Current item: shared SETLOCAL/ENDLOCAL help

Spec: `specifications/08-command-catalogue-and-utilities/help/setlocal.md`.
Status: **done**.

- Specification delta: bare HELP lists SETLOCAL and ENDLOCAL, but neither has
  a direct `/?` or `HELP` route.
- Task: use one page for both commands and prove all four routes are
  byte-identical without changing localization state.
- Red: the focused test failed because `SETLOCAL /?` still opened a scope.
- Fix: both commands route `/?` before state changes; one shared page is
  registered for `SETLOCAL`, `ENDLOCAL`, and both external HELP topics.
- Green: all four routes are byte-identical, scope remains unchanged, session
  tests pass 45/45 and invocation tests pass 51/51.
- Next action: select GOTO, SHIFT or REM from the remaining commands listed by
  bare HELP that still lack a detailed shared page.

## Current item: shared GOTO help

Spec: `specifications/08-command-catalogue-and-utilities/help/goto.md`.
Status: **done**.

- Specification delta: GOTO is listed by bare HELP but lacks both direct and
  external detailed-help routes.
- Task: register an implemented-subset page and prove `GOTO /?` and `HELP GOTO`
  are byte-identical without requesting a jump or ending a batch.
- Red: the focused test failed because `GOTO /?` was interpreted as a label.
- Fix: route `GOTO /?` before label resolution and register the GOTO subset in
  the shared help source.
- Green: direct and external help are byte-identical, the session continues,
  session tests pass 46/46 and invocation tests pass 51/51.
- Next action: add the next missing detailed page from SHIFT or REM.

## Current item: shared SHIFT help

Spec: `specifications/08-command-catalogue-and-utilities/help/shift.md`.
Status: **done**.

- Specification delta: SHIFT is listed as an available internal command but
  lacks direct and external detailed-help routes.
- Task: register its implemented plain and `/0` through `/9` forms, and prove
  `SHIFT /?` cannot alter batch parameters.
- Red: `SHIFT /?` produced no help page because it fell through option parsing.
- Fix: route `/?` before parsing and register the plain and `/n` forms in the
  shared help source.
- Green: `SHIFT /?` and `HELP SHIFT` are byte-identical; a batch test proves
  parameters remain unchanged. Session tests pass 47/47 and invocation tests
  pass 52/52.
- Next action: add the remaining detailed page for REM.

## Current item: shared REM help

Spec: `specifications/08-command-catalogue-and-utilities/help/rem.md`.
Status: **done**.

- Specification delta: REM is listed as available but lacks direct and
  external help.
- Task: reserve only the complete `REM /?` form for shared help while retaining
  comment consumption for every other REM argument.
- Red: `REM /?` was consumed completely as a comment, so no help was shown.
- Fix: detect only the exact trimmed `/?` argument before the existing no-op
  comment path and register the REM page in the shared help source.
- Green: `REM /?` and `HELP REM` are byte-identical; `REM /? text` remains a
  comment and preserves error level. Session tests pass 48/48 and invocation
  tests pass 52/52.
- Next action: all commands currently listed by bare HELP have detailed routes;
  select a separate command behavior or revisit an explicitly open spec item.

## Current item: unknown HELP topic

Spec: `specifications/08-command-catalogue-and-utilities/help/help.md`.
Status: **done**.

- Specification delta: the measured unknown-topic behavior was not yet
  specified or protected.
- Task: require `HELP topic` and `HELP.EXE topic` to report the same stderr
  message, no stdout and status 1; update the stale registered-command list.
- Measurement: both routes already had the documented behavior, so this was a
  specification-and-regression task rather than an implementation change.
- Green: the new exact regression test passes; session tests pass 49/49 and
  invocation tests pass 52/52.
- Next action: the remaining HELP gaps are broader paging/terminal behavior and
  the full module ABI, not another small command-help delta.

## Current item: HELP specification consistency audit

Spec: `specifications/08-command-catalogue-and-utilities/05-command-documentation.md`
and the implemented command help entries. Status: **done**.

- Audit found six command pages and the shared documentation rule still
  describing external HELP as a future prerequisite.
- Task: update only those claims to the shipped `HELP`/`HELP.EXE` behavior.
  Paging, terminal behavior and ABI breadth remain explicitly open elsewhere.
- Validation: the existing direct/external equivalence and full HELP suites
  remain the acceptance gate.

## Current item: invalid SHIFT options

Spec: `specifications/08-command-catalogue-and-utilities/help/shift.md`.
Status: **done**.

- Specification delta: only plain SHIFT and `/0` through `/9` are valid.
  Every other non-empty option must fail without shifting.
- Task: protect the message, status 1 and unchanged parameters with a batch
  regression, then tighten parser dispatch.
- Red: `SHIFT /x` silently performed a plain shift and left status 0.
- Fix: accepted arguments are now exhaustively limited to empty or `/0`–`/9`;
  every other argument reports the specified error without mutation.
- Green: the focused batch regression passes; session tests pass 49/49 and
  invocation tests pass 53/53.
- Next action: continue with another independently specified SHIFT edge case
  or select another explicitly open command behavior.

## Current item: initial TYPE command

Spec: `specifications/08-command-catalogue-and-utilities/help/type.md`.
Status: **done**.

- Selection: TYPE is the smallest missing internal command that immediately
  improves normal CMD use.
- Scope: one regular virtual file, byte-exact stdout, `/ ?` help, missing
  operand and path errors. Wildcards, devices and multiple inputs remain open.
- Task: establish the red single-file/binary test and shared help test, then
  add the internal dispatcher module and affected regressions.
- Red: `TYPE` was treated as an unknown external command; the help route was
  absent.
- Fix: add the internal TYPE module, virtual path resolution and byte-exact
  output. Register direct/external shared help and the bare HELP catalogue.
- Green: binary/space-path, missing operand/file, and shared help tests pass.
- A missing file initially surfaced the host OS text; it was normalized to the
  specified `The system cannot find the path specified.` command error.
- Green final: invocation 55/55, session 50/50, Clippy clean, and diff check
  clean.
- Next action: add the next smallest filesystem command, likely single-file
  DELETE/ERASE or `DIR /B`; keep COPY option semantics separate.

## Current item: `DIR /B`

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Selection: DIR /B is the smallest useful directory command and provides the
  listing primitive needed before delete, copy and move wildcard work.
- Scope: one directory or filename pattern, bare case-folded output, hidden-dot
  omission, direct/external help and basic path errors.
- Red: `DIR /B` followed host `/usr/bin/dir` instead of an internal command.
- Fix: add the internal DIR /B module, reuse shared wildcard matching, and list
  one directory with bare sorted names and virtual path resolution.
- Green: directory, quoted path, filename wildcard and missing-path tests pass;
  direct/external help is byte-identical. Session tests pass 51/51 and
  invocation tests pass 57/57.
- Next action: add the first non-recursive DEL/ERASE single-file subset, or
  continue DIR with another independently specified switch.

## Current item: single-file DEL/ERASE

Spec: `specifications/08-command-catalogue-and-utilities/help/del.md`.
Status: **done**.

- Selection: a single regular-file deletion is the smallest destructive
  filesystem behavior after TYPE and DIR /B.
- Scope: one quoted or unquoted virtual path, DEL and ERASE aliases, shared
  help, missing input/path errors, and directory refusal. Wildcards and flags
  remain unsupported.
- Red: both names reached external resolution and produced status 9009.
- Fix: add one internal DEL/ERASE module using virtual path resolution and
  symlink_metadata; only regular files may be deleted.
- Green: aliases, quoted/case-insensitive paths, missing inputs/files and
  directory refusal pass. Four help routes are byte-identical. Session tests
  pass 52/52 and invocation tests pass 59/59.
- Next action: add the single-file MOVE/rename subset before broad COPY flags.

## Current item: single-file MOVE

Spec: `specifications/08-command-catalogue-and-utilities/help/move.md`.
Status: **done**.

- Selection: MOVE provides immediate rename/move usability after single-file
  DELETE while avoiding COPY's overwrite and text/binary flag matrix.
- Scope: one regular source, one target, existing-directory destination,
  no-overwrite safety, same filesystem, measured success line and shared help.
- Red: MOVE was not registered internally and returned status 9009.
- Fix: add exact two-operand parsing, regular-file checks, existing-directory
  destination handling, same-filesystem rename and no-overwrite protection.
- Green: rename, directory destination and overwrite refusal pass; shared help
  is byte-identical.
- Next action: add the single regular-file COPY subset.

## Current item: COPY omitted target

Spec: `help/copy.md`. Status: **done**.

- One source with no target copies into the current directory; same-location
  copy still follows self-copy refusal.

## Current item: COPY concatenation

Spec: `help/copy.md`. Status: **done for one + operand list**.

- Default concatenation uses `/A` semantics and one trailing 0x1A; `/B` keeps
  all source bytes. Destination may be explicit or current-directory/name
  policy.

## Current item: COPY /A

Spec: `help/copy.md`. Status: **done**.

- `/A` reads only through the first 0x1A and writes one trailing 0x1A. The
  shared copy primitive receives a binary/text mode for future XCOPY reuse.

## Current item: COPY /V

Status: **done**.

- `/V` verifies binary, `/A` and concatenated destination bytes against intended
  output and reports explicit failure.

## Current item: MOVE /Y and directory move

Spec: `help/move.md`. Status: **done on same filesystem**.

- `/Y` overwrites one existing regular destination; without it no overwrite.
- One non-symlink directory can be renamed or moved into an existing directory.
  Wildcards, `/-Y`, interactive prompts and cross-filesystem fallback remain.

## Current item: MOVE wildcard

Status: **done**.

- One source wildcard moves matching files/directories into an existing
  directory using `/Y` collision policy.

## Current item: single-file COPY

Spec: `specifications/08-command-catalogue-and-utilities/help/copy.md`.
Status: **done**.

- Selection: complete the core TYPE/DIR/DEL/MOVE/COPY usability set.
- Scope: one regular source, one regular or directory target, byte-exact
  copying, measured success output, non-interactive overwrite and self refusal.
- Red: COPY was not internally registered and returned status 9009.
- Fix: add one byte-copy module, share quote-aware file operand parsing with
  MOVE, support directory destinations and protect self/symlink targets.
- Green: binary bytes, overwrite, directory target, self refusal and shared
  help pass.
- Core usability set now covers TYPE, DIR /B, DEL/ERASE, MOVE and one-file
  COPY. Broader flags and wildcard behavior remain explicitly open.

## Current item: single-pattern COPY wildcard

Spec: `specifications/08-command-catalogue-and-utilities/help/copy.md`.
Status: **done**.

- Specification delta: one source wildcard may copy regular-file matches into
  one existing directory.
- Task: require sorted matching, per-name output, aggregate count, no-match
  failure and no destination-file interpretation.
- Red: wildcard names were treated as literal missing paths.
- Fix: split source directory/pattern, enumerate regular-file matches in
  case-folded order, require an existing target directory and reuse the
  protected one-file copy routine.
- Green: two matches copy in stable order, no-match reports the file error,
  and the existing single-file COPY tests remain green.
- Next action: widen another independently specified filesystem operation.

## Current item: FOR/IF parameter help

Specs: command-owned help pages for FOR and IF. Status: **done**.

- Both help strings now explain each accepted syntax form and parameter.
- Tests assert parameter coverage for `%x`, FOR modes/options and all IF
  conditions/modifiers/operators/blocks.
- Direct and external HELP remain byte-identical through command-owned sources.

## Current item: parameter-complete command help

Spec: command-owned help policy. Status: **done for all current commands**.

- Audit covered CD, ECHO, SET, EXIT, CALL, GOTO, SHIFT, REM, TYPE, DEL/ERASE,
  COPY, MOVE, SETLOCAL/ENDLOCAL, DIR, FOR and IF.
- Every accepted positional operand, simple flag and recognized state option is
  now accompanied by a short meaning; service-blocked accepted options remain
  explicitly labeled.
- Runtime tests cover command-owned dispatch and detailed parameter presence
  for the complex FOR, IF and DIR help pages.

## Current item: ordinary FOR wildcards

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **in progress**.

- Task: expand `*`/`?` in ordinary literal sets through the shared
  mount-visible directory enumeration. Non-wildcard literal items remain
  literal; no-match patterns produce no iterations.
- Fix: literal wildcard items use `matching_entries`; ordinary sets retain
  files and directories, while `/D` continues to filter directories.
- Green: wildcard expansion, literal preservation and no-match behavior pass;
  all eleven FOR-focused regressions pass.

## Current item: non-parenthesized IF bodies

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`.
Status: **in progress**.

- Task: allow one plain command body after a supported IF condition; the rest
  of the line, including `&`, belongs to the IF body. Plain `else` remains
  command text.
- Fix: split the condition's final operand from the remainder, parse the entire
  remaining line as the true body, and retain the parenthesized ELSE path
  unchanged.
- Green: parser and runtime tests prove plain bodies and `&` ownership for true
  and false conditions.

## Current item: FOR grouped and nested bodies

Status: **done after regression audit**.

- Added focused runtime proof for parenthesized grouped bodies and nested loops.
- Existing parser/runtime already handled both; stale spec/help entries were
  corrected rather than adding duplicate logic.

## Current item: SHIFT boundaries

Status: **done after regression audit**.

- Covered `/0`, `/2`, `/9`, `%0`/`%2` movement and unchanged `%*`.

## Current item: FOR path modifiers

Spec: `help/for.md`. Status: **in progress**.

- Task: implement `%~x`, `f`, `d`, `p`, `n`, combinations and quote removal
  through virtual paths. Attributes/short names/time/size/PATH search remain
  open.
- Fix: command and raw command trees substitute `%~...var` after direct `%var`
  expansion, deriving components through the virtual-path resolver for `f`.
- Green: `%~nxi`, `%~di%~pi` and `%~fi` are covered on wildcard-expanded paths.

## Current item: REN / RENAME

Spec: `specifications/08-command-catalogue-and-utilities/help/ren.md`.
Status: **done for single file/directory names**.

- Implemented one regular file or directory rename in place, with aliases,
  virtual path lookup, destination-name-only validation and no overwrite.
- `/ ?` and HELP share the command-owned text. Wildcard substitution and
  case-only rename remain open.

## Current item: REN wildcard substitution

Spec: `help/ren.md`. Status: **in progress**.

- Task: one source wildcard pattern maps captures into a target name pattern;
  visible entries remain in one directory and collisions are atomic per
  selected rename.

## Current item: GOTO duplicate/backward audit

Status: **done; existing behavior proven**.

- First duplicate label and terminating backward jump are now covered.

## Current item: TYPE multiple files

Spec: `help/type.md`. Status: **done**.

- TYPE writes multiple explicit operands in argument order without separators
  and uses the shared path/read error behavior. Wildcards/devices remain open.

## Current item: TYPE wildcard operands

Status: **done**.

- Each explicit operand may contain one filename `*`/`?` pattern; regular
  matches are sorted within that operand and concatenated without separators.

## Current item: MD/RD directory operations

Specs: `help/md.md` and `help/rd.md`. Status: **in progress**.

- Task: MD creates one nested path; RD removes one empty directory. Recursive
  `/S`, `/Q`, multiple paths and extension-disabled behavior remain open.
- Green: MD creates intermediate directories; RD removes empty directories and
  refuses file, non-empty and current directory. Alias/help tests pass.

## Current item: RD /S /Q
Spec: `help/rd.md`. Status: **done for quiet recursive deletion**.

- `/S /Q` delegates final tree removal to the safely resolved native directory.
  Interactive `/S` and `/Q` without `/S` remain explicitly rejected.

## Selected item: RD /S interactive multiple operands
Spec: `specifications/08-command-catalogue-and-utilities/help/rd.md`.
Status: **done**.

- A negative or EOF answer preserves that operand and the command continues to
  the next directory operand.
- A Y/YES answer removes only that operand.
- Planned red: `rd /s one two`, answer `N` then `Y`, must preserve `one` and
  remove `two`.
- Baseline:
  `cargo test --offline --locked --test invocation rd_s_confirms_before_removing_the_tree -- --exact --nocapture`.
- Red: `rd_s_confirm_continues_to_multiple_operands` failed because a negative
  answer returned after the first prompt.
- Fix: a denied operand sets a denied state, continues the operand loop, and
  leaves status 1 if any operand was denied.
- Final: 21 RD-filtered invocation tests pass, strict Clippy passes, and
  `git diff --check` passes.
- Next action: continue with the next eligible command or flag item.

## Current item: COPY help drift

Spec: `specifications/08-command-catalogue-and-utilities/help/copy.md`.
Status: **done**.

- Runtime help incorrectly grouped source wildcards under unsupported behavior
  although one pattern into an existing directory is implemented.
- Fix: describe `source`, `target`, `*`/`?` and directory-target behavior, and
  narrow the open list to switch/wildcard-destination cases.

## Current item: XCOPY reuse boundary

Spec: `specifications/08-command-catalogue-and-utilities/help/xcopy.md`.
Status: **done; specification/prerequisite only**.

- XCOPY owns traversal, directory creation, filtering, prompts and summaries.
- Shared filesystem enumeration and the existing COPY file primitive remain
  mandatory reuse points; no host `cp` fallback or parallel path engine.
- `copy_one` is now `pub(super)` for a future XCOPY module. No XCOPY behavior
  was claimed or implemented in this step.

## Current item: TREE external module

Spec: `specifications/08-command-catalogue-and-utilities/help/tree.md`.
Status: **done**.

- TREE.EXE is the active external command proof; module-owned help, `/A`,
  `/F`, `/E`, recursion and shared filesystem/stdout callbacks.
- Direct and explicit `TREE.EXE` lookup, `/ ?`, hidden entries, symlink-directory
  non-recursion and cached command-file restoration are covered.
- Checks: `cargo test --offline --locked --test invocation tree_ -- --nocapture`
  (3 passed); build recovery test (1 passed); strict Clippy and `git diff
  --check` passed.
- `CSCRIPT`/`WSCRIPT` are explicitly queued as separate child-process commands,
  and as a separate project/package, never in-process module engines.

## Current item: PROMPT command

Spec: `specifications/07-command-interpreter-and-batch/02-interactive-prompt.md`.
Status: **done**.

- `PROMPT [text]` changes the session variable; bare `PROMPT` restores `$P$G`.
- `PROMPT /?`, `HELP PROMPT`, the bare HELP catalogue and command-owned help are
  wired.
- Red test failed before dispatch. Final invocation test and pseudo-terminal
  immediate-change test passed.
- Next action: define the first safe process-visibility stub (TASKLIST), then
  implement TASKKILL separately without conflating enumeration and termination.

## Current item: MD multiple paths

Spec: `specifications/08-command-catalogue-and-utilities/help/md.md`.
Status: **done**.

- DOS 6.22 file-operation subset; modern multi-path syntax is the first open
  MD behavior.
- Red test confirmed the previous implementation treated the full line as one
  path. MD now parses operands, creates each nested/quoted path in order, and
  then reports success.
- Check: focused multi-path test passed; next run covers existing MD/RD and
  command-help regressions.
- Next action: continue with the next smallest open process-flow/file-operation
  behavior before DOSKEY.

## Current item: RD multiple paths

Spec: `specifications/08-command-catalogue-and-utilities/help/rd.md`.
Status: **done**.

- DOS 6.22 file-operation subset; RD's next open behavior is processing
  multiple explicit paths in one invocation.
- Red test confirmed a second operand produced a syntax error. RD now applies
  its options to every explicit path, preserving per-path safety checks.
- Check: focused multi-path test passed; next run covers all RD regressions and
  command-owned help.
- Next action: continue with the next smallest open process-flow/file-operation
  behavior before DOSKEY.

## Current item: DEL multiple names

Spec: `specifications/08-command-catalogue-and-utilities/help/del.md`.
Status: **done**.

- DOS 6.22 file-operation subset. `/P` remains blocked until commands receive
  a bounded input/confirmation service rather than direct `stdin` access.
- Red test confirmed multiple operands were rejected. DEL/ERASE now processes
  explicit names and patterns in order, including quoted operands, and stops on
  the first error.
- Check: focused multi-name test passed; next run covers all DEL regressions and
  command-owned help.
- Next action: continue with the next smallest open process-flow/file-operation
  behavior before DOSKEY.

## Current item: COPY /B and /Y

Spec: `specifications/08-command-catalogue-and-utilities/help/copy.md`.
Status: **done**.

- `/B` explicitly selects the existing binary transfer; `/Y` explicitly permits
  overwrite in the current non-interactive subset. Unknown switches still fail.

## Architecture decision: standardized command modules

Specs: `specifications/04-architecture.md`,
`specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`
and `05-command-documentation.md`. Status: **documented**.

- Both built-ins and external modules use a declaration containing name,
  aliases, simple flags, valued options, help availability and environment
  presets.
- Command code owns typed options, runtime help and behavior. Dispatcher code
  only locates/dispatches.
- Commands use a common phase split: parse, derive options, query shared
  filesystem/session services, render through host streams.
- DIR is the first documented migration candidate; DIRCMD and the remaining
  modes are not implemented by this architecture change.

- DIR option reference: the local C# implementation establishes the useful
  typed-option shape and `DIRCMD` override model. The behavior remains subject
  to version-appropriate reference tests; Wine is not required to implement
  each option for it to remain in scope.

## Current item: DIR /B /L

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/L` beside `/B` in either order and lowercase display only,
  retaining original-name case-folded sort and path matching.
- Red: `/L` was rejected as an unsupported option.
- Fix: introduce a typed subset `DirOptions { bare, lowercase, target }`;
  parse `/B` and `/L` independently and lowercase only rendered names.
- Green: both option orders produce identical lowercase bytes and all existing
  DIR /B tests remain green.

## Architecture decision: centralized culture formatting

Specs: `specifications/04-architecture.md`,
`specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`
and `help/dir.md`. Status: **documented**.

- Rust has no standard locale-aware `DateTime`/number renderer equivalent to
  .NET `CultureInfo`.
- DIR and external modules must use a versioned host culture service rather
  than local `strftime`, environment parsing or copied locale tables.
- Platform providers may use Windows locale APIs or an explicit Unix
  provider/fallback; service failure is reported instead of silently switching
  culture.
- Next action: add another independent simple DIR flag such as `/D`/wide or
  detailed-mode presentation after its output spec is fixed.

## Current item: DIR /D wide output

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: add a typed wide presentation mode, deterministic 80-column redirected
  rows, bracketed directories and compatible `/L`, without headers/summaries.
- Red: `/D` was rejected as unsupported.
- Fix: retain entry kind, add `wide` to typed options, split bare/wide renderers
  and use equal-width rows at a deterministic 80-column width.
- Green: `/D /L` brackets directories, lowercases names and all six DIR
  regressions pass.
- Next action: add the next independent presentation or valued flag.

## Current item: DIR /W

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/W` separately but map the current subset to the same wide
  renderer as `/D`, proving later `/D`-specific behavior can be added without
  changing the parser.
- Red: `/W` was rejected as unsupported.
- Fix: typed `wide` and `columns` flags are parsed independently and currently
  share the wide renderer.
- Green: `/W` is byte-identical to `/D`; all seven DIR regressions pass.
- Next action: add another independent valued/presentation option.

## Current item: terminal width for DIR

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: add a shared Unix platform terminal-width query, use it for `/D` and
  `/W`, and retain 80 columns for redirected/non-terminal output.
- Fix: `platform::terminal_width` queries attached stdout with `TIOCGWINSZ`;
  redirected output returns `None`, and DIR keeps the 80-column fallback.
- Green: unit tests prove supplied widths change column wrapping; integration
  DIR tests still use the deterministic redirect fallback.
- Next action: add the next independent presentation option or continue the
  explicit detailed-output backlog.

## Current item: DIR /4 option state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/4` into typed options without pretending bare/wide output
  contains dates; detailed rendering will consume it later.
- Red: `/4` was rejected as an unknown option.
- Fix: add `four_digit_year` to typed DIR options and accept it alongside
  bare/wide modes. Existing renderers intentionally ignore it.
- Green: bare output remains byte-identical and all eight DIR regressions pass.
- Next action: add another independently testable DIR option, or detailed
  metadata/rendering.

## Current item: DIR /C option state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/C` and `/-C` into a typed `thousand_separator` value while
  preserving bare/wide bytes. Default remains enabled for later detailed
  output; the last explicit command-line form wins.
- Red: both `/C` forms were rejected as unknown.
- Fix: default `thousand_separator` to true, then apply explicit forms in token
  order.
- Green: all combinations preserve current bare output and all nine DIR
  regressions pass.
- Next action: add another independently testable presentation flag or
  detailed metadata rendering.

## Current item: DIR /N format state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/N` into an independent detailed-layout choice, while preserving
  currently available output until metadata and culture renderers exist.
- Red: `/N` was rejected as unsupported.
- Fix: add `long_format` to typed options. Current bare/wide output remains
  unchanged until detailed rows have metadata.
- Green: `/B /N` remains byte-identical and all ten DIR regressions pass.
- Next action: add another independent state-only flag or begin the detailed
  metadata service.

## Current item: DIR /P paging state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/P` into typed state without faking paging; redirected/current
  output remains byte-identical until the shared terminal pager exists.
- Red: `/P` was rejected as unsupported.
- Fix: add `pause` to typed options. It is not used by renderers until a
  terminal paging service owns prompt/input behavior.
- Green: redirected output remains byte-identical and all eleven DIR tests
  pass.
- Next action: add another state-only option or implement the shared metadata
  prerequisite.

## Current item: DIR /Q owner state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/Q` into typed state without inventing an owner string; detailed
  output remains unchanged until ownership metadata is centralized.
- Red: `/Q` was rejected as unsupported.
- Fix: add `show_owner` to typed options. Current renderers deliberately ignore
  it until shared owner metadata exists.
- Green: bare output remains byte-identical and all twelve DIR regressions
  pass.
- Next action: add another state-only option or implement shared file metadata.

## Current item: DIR /R stream state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/R` into typed state without attempting native alternate-data
  stream enumeration before the shared filesystem service supports it.
- Red: `/R` was rejected as unsupported.
- Fix: add `show_streams` to typed options. No stream traversal occurs until the
  filesystem service explicitly owns that operation.
- Green: bare output remains byte-identical and all thirteen DIR tests pass.
- Next action: add another state-only option or implement shared metadata and
  stream services.

## Current item: DIR /X short-name state

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: parse `/X` into typed state without fabricating short names; detailed
  output awaits centralized short-name metadata.
- Red: `/X` was rejected as unsupported. The old unknown-option regression used
  `/X`, so it now uses `/Z`.
- Fix: add `show_short_names` to typed options; no aliases are generated.
- Green: bare output remains byte-identical and all fourteen DIR regressions
  pass.
- Next action: add another state-only option or implement shared metadata.

## Current item: shared directory-entry metadata

Spec: `specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`.
Status: **done**.

- Task: extend the central visible-entry record with size and timestamps while
  preserving mount visibility. Unsupported platform timestamps remain `None`.
- Fix: `Drives::entries` now returns size and modified/created/accessed
  `SystemTime` values from the same metadata lookup used for visibility.
  Unsupported timestamps are `None`; DIR consumes the central record.
- Green: the focused unit test verifies file size/type/modified metadata and
  strict Clippy passes.
- Next action: add the smallest detailed DIR renderer using this record.

## Current item: initial DIR /N renderer

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: use shared entry metadata for one timestamp/type/size/name row. No
  headers or totals; owner, short names and streams remain state-only.
- Fix: `/N` now renders shared modified time, `<DIR>` or byte size, and name.
  A deterministic ISO-like UTC fallback honors `/4`; `/C` groups file sizes.
- Green: detailed metadata and existing `/B /N` compatibility tests pass.
- Next action: add detailed headers/totals or valued DIR options.

## Current item: DIR /N summaries

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: append file/directory counts and total regular-file bytes to `/N`.
  Keep free bytes explicitly unavailable.
- Fix: count the same visible entries used for rendering; apply `/C` grouping
  to total bytes and append two summary rows.
- Green: `/N` rows plus file/directory counts and byte total pass; `/B /N`
  remains summary-free.
- Next action: add the volume/path header or the shared free-space service.

## Current item: DIR available-byte summary

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: obtain free/available bytes through central platform volume metadata
  for the resolved directory, and append it to the `/N` directory summary.
- Fix: Unix `platform::available_bytes` uses `statvfs`; `Drives` resolves the
  virtual directory first. `/N` formats the value through the existing
  thousand-separator helper.
- Green: detailed output now includes `bytes free`; focused test passes.
- Next action: add volume label/serial or entry metadata ownership.

## Current item: DIR /B /S

Spec: `help/dir.md`. Status: **done for bare full-path recursion**.

- Recursive mount-visible traversal preserves full virtual paths and does not
  follow symlink directories. Detailed `/S` remains open.

## Current item: DIR /A and /O

Status: **done for H/D attributes and N/E/S/D/G sorting**.

- `/A` accepts hidden and directory selectors with negation.
- `/O` accepts name/extension/group/size/time and ordered reverse keys; bare
  `/O` means group-then-name. Other attributes/sort services stay open.

## Current item: DIR /T

Status: **done**.

- `/T:W`, `/T:C` and `/T:A` select modified/created/accessed time for detailed
  rendering and `/O:D`; bare output remains unchanged.

## Backlog: migrate internal command help

Specs: `specifications/08-command-catalogue-and-utilities/05-command-documentation.md`
and `13-command-flag-workflow.md`. Priority: **medium**.

- Goal: move each internal command's runtime `HELP_TEXT` beside its parser and
  behavior; `interpreter/help.rs` becomes lookup/dispatch only.
- Sequencing: one command per bounded item, preferably after its current
  correctness work stabilizes and before another major option expansion.
- Acceptance: the command declaration supplies accepted options, direct `/?`
  and external `HELP` remain byte-identical, and `help.rs` retains no duplicate
  text for the migrated command.
- Suggested order: DIR first because its option surface is active and drift has
  already occurred, then FOR/IF and the smaller built-ins.

- Migration complete for the current help catalogue: FOR, IF, CD/CHDIR, ECHO,
  SET, EXIT, CALL, SETLOCAL/ENDLOCAL, GOTO, SHIFT, REM, TYPE, DIR, DEL/ERASE,
  MOVE and COPY now own their runtime text. `help.rs` retains only the command
  catalogue, lookup and generic unknown-topic behavior.

## Current item: migrate DIR help

Spec: `specifications/08-command-catalogue-and-utilities/05-command-documentation.md`.
Status: **done; expanded to all current internal commands**.

- Task: move DIR's runtime text from `interpreter/help.rs` to `interpreter/dir.rs`
  without changing bytes; central help only dispatches to the command-owned
  constant.
- Follow-up for FOR and IF: after migration, expand each command-owned page
  with one explanation per accepted form/parameter and a capability-status
  label, deriving it from the command declaration.
- Green: all 21 help-focused regressions pass and strict Clippy is clean.

## Current item: default detailed DIR

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reported delta: plain `DIR` still emits the old unimplemented diagnostic
  despite the `/N` renderer being available.
- Task: default to the detailed renderer unless `/B`, `/D` or `/W` explicitly
  selects another presentation.
- Fix: absent presentation switches imply `long_format`; `/Q` and `/X` now
  naturally select detailed mode as required by the Windows observation.
- Green: plain DIR equals explicit `/N` body output, and `/Q /X` returns a
  successful detailed listing.

## Current item: synchronized DIR runtime help

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reported stale text described only `/B` and claimed detailed listing open.
- Fix: runtime help now lists default detailed, `/B`, `/D`, `/W`, `/N`, `/4`,
  `/C`, `/-C`, `/L`, `/P`, `/Q`, `/R` and `/X`, and distinguishes recognized
  but service-blocked flags from implemented output.
- Policy correction: runtime `/?` must enumerate every currently accepted
  flag, including flags whose output capability is still service-blocked.
- General help policy requires every accepted parameter to appear with an
  explicit working or recognized-open status. Not-yet-accepted target options
  stay in specs but are omitted from runtime help.

## Spec refinement: modern DIR reference

Source: Microsoft Windows `dir` command reference. Status: **documented**.

- Runtime `/?` remains an accepted-subset inventory, not a transcript of the
  full Windows help.
- Modern target details added: `/B` overrides `/W`, `/L` target is lowercase
  unsorted, multiple filename operands, and `/A` conjunctive/negated values.
- Current `/L` still sorts, so this is now an explicit implementation delta.

## Current item: DIR /L unsorted order

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: stop case-fold sorting when `/L` is present while retaining the
  existing sorted order for ordinary DIR /B.
- Fix: sorting is skipped in lowercase mode, preserving enumeration order;
  non-`/L` output retains case-insensitive sort.
- Green: unit test proves input order is preserved, integration tests prove
  lowercase and option-order equivalence, and all seventeen DIR tests pass.

## Source policy: command documentation

Spec: `specifications/05-compatibility-and-sources.md`.
Status: **done**.

- Unmeasured command behavior starts from the Microsoft Windows Commands page.
- Direct native-Windows measurements take precedence when available.
- Wine remains secondary and cannot override the Microsoft/native-Windows
  baseline.

## Current item: DIR /N directory header

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Task: prefix `/N` with the centrally resolved virtual directory path and one
  blank line, while keeping `/B` header-free.
- Fix: resolve `shown(directory)` once and prepend ` Directory of ...`.
- Green: `/N` contains header, blank line, rows and summaries; `/B` remains
  header-free.
- Next action: add volume label/serial or shared free-space metadata.

## Spec correction: volume identity follows resolved target

Spec: `specifications/06-virtual-paths-and-environment/10-volume-identity.md`.
Status: **documented, not implemented**.

- Correction: aliases/mappings to the same underlying volume share native
  label/serial; a nested target on another filesystem changes volume identity.
- Windows reference: OS volume serial/label come from
  `GetVolumeInformation`; `GetVolumePathName` follows junction/mounted-folder
  chains. The serial is not the physical disk manufacturer's serial and is not
  FAT/NTFS-only at the API boundary.
- Usability correction: every resolved mount gets a displayed 32-bit serial.
  UUID/device identity is preferred; network/FUSE/tmpfs/overlay falls back to a
  versioned hash of mount/filesystem identity or boot identity plus `st_dev`.
- Version 1 UUID presentation uses the final 32-bit canonical UUID group
  directly, preserving easy lookup against `blkid` and `/dev/disk/by-uuid`.

## Spec: virtual volume identity

Spec: `specifications/06-virtual-paths-and-environment/10-volume-identity.md`.
Status: **documented, not implemented**.

- Label precedence: explicit virtual override, platform label, mapped root
  basename, drive letter, unavailable.
- Serial precedence: explicit override, platform serial, stable UUID/device
  identity, versioned hash of mapping identity, unavailable.
- UUID/PARTUUID truncation is forbidden; the complete persistent identity is
  hashed. Generated labels are not stored, while explicit labels and serials
  survive native rename or remap changes according to configured lifetime.

## Current item: DIR detailed-mode diagnostic

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reported delta: `DIR /Q /X` uses the misleading `without /B` message even
  though both flags are recognized.
- Task: reserve an explicit detailed-renderer diagnostic for recognized option
  sets that lack `/B`, `/D` or `/W`.
- Red: `DIR /Q /X` incorrectly said `DIR without /B is not supported yet.`
- Fix: separate the detailed-renderer blocker from the multiple-path grammar
  error.
- Green: recognized detail options now report `DIR detailed output is not
  implemented yet.`; all fifteen DIR regressions pass.

## Backlog: DIR detailed output

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **pending, explicitly tracked**.

- Deliverables: volume label/serial header, `Directory of` path, detailed entry
  rows, file/directory totals, byte/free-byte summary and locale formatting.
- Prerequisites: typed filesystem metadata, volume metadata service,
  culture-formatting service and terminal dimensions/paging service.
- Scope boundary: `/B` remains header/summary-free; `/D` and `/W` gain the
  selected non-bare header/summary behavior only when that layer is ready.

## Current item: shared mount-aware enumeration

Spec: `specifications/06-virtual-paths-and-environment/03-virtual-path-resolution.md`.
Status: **done**.

- Reported architectural concern: path resolution is central, but DIR, COPY
  and DEL duplicated native `read_dir` plus mount-visibility logic.
- Task: add one `Drives` enumeration service and migrate those commands.
  Command-specific wildcard and file-kind rules remain local.
- Fix: `Drives::entries` now performs native enumeration plus child-path
  mount/exclusion visibility checks. DIR, COPY and DEL consume it; their
  wildcard, dot-hidden and file-kind policies remain command-specific.
- Green: all 68 invocation regressions pass, including the hidden mount case.
  The TREE/other-module ABI callback is still an explicit future prerequisite;
  no external command may implement an independent native-root traversal.

## Current item: module filesystem callback

Spec: `specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`.
Status: **done**.

- Specification delta: interface version 2 must expose central mount-aware
  directory enumeration to native command modules without native paths.
- Task: append a C-stable enumerate callback and visitor kind contract, wire it
  to `Session`/`Drives::entries`, bump the module markers, and preserve HELP
  behavior and loader regressions.
- Fix: the main context is version 2 while the independent filesystem service
  begins at version 1. HELP.EXE rejects a missing or incompatible service,
  providing an end-to-end check that the loader supplies a valid service
  pointer without coupling HELP to enumeration.
- Green: loader and HELP regressions pass with strict Clippy.

## Architecture decision: module-owned help and shared parsing

Specs: `specifications/04-architecture.md`,
`specifications/08-command-catalogue-and-utilities/05-command-documentation.md`,
`11-native-prefixed-modules.md` and the workflow spec. Status: **documented**.

- External command modules own their flag declaration, command-specific
  behavior and runtime help text.
- Common argument splitting, quoting, flag detection, unknown-option handling
  and parsed argument values are supplied as an optional versioned host
  service; raw arguments remain available for exceptional grammars.
- The generic filesystem service grows centrally from command needs. Modules
  never receive native roots or command-specific backdoors.
- Existing internal shared help remains transitional; new external modules do
  not duplicate runtime text in the host.

## Current item: shared module argument parser

Spec: `specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`.
Status: **done**.

- Task: add an independently versioned optional argument service to
  `ModuleContext`, classify existing host-split tokens against declared flags,
  and make HELP.EXE consume it as the first contract user.
- Scope: positional, `/?`, known one-letter flags and unknown slash tokens;
  repeated/value policies remain explicit follow-up work.
- Fix: a separately versioned `ModuleArguments` service classifies already
  host-split tokens. HELP.EXE is the first consumer and maps `/?` to the bare
  help catalogue while retaining unknown slash tokens as topics.
- Green: HELP topic, unknown-option and `HELP.EXE /?` regressions pass; strict
  Clippy is clean. Repeated flags and valued options remain open.

## Current item: module filesystem read callback

Spec: `specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`.
Status: **done**.

- Specification delta: the filesystem service must mediate regular-file reads,
  not only directory enumeration.
- Task: add a bounded chunk-callback read operation to the independently
  versioned service and require HELP.EXE to reject older/missing revisions.
- Fix: filesystem service version 2 supplies `read_file` beside
  `enumerate_directory`. Reads are capped to 16 KiB callback chunks, resolve
  only through the virtual path service, reject symlinks/non-files and expose
  no native path.
- Contract: HELP.EXE now requires both operations from the compatible service,
  proving the loader supplies a generic filesystem service rather than a
  command-specific enumeration field.
- Green: TYPE byte-copy, HELP module, loader and strict Clippy checks pass.
- Architecture correction: filesystem access is exposed through one
  versioned `ModuleFilesystem` service pointer on `ModuleContext`, not as
  unrelated operation fields. Directory enumeration is currently its first
  operation; future metadata/open/read/write operations extend this service.
- Fix: ABI and module markers use version 2. The loader supplies the
  session-backed service; enumeration delegates to the shared mount-aware
  `Drives::entries` implementation and returns borrowed names plus stable kind
  codes. No native path crosses the ABI.
- Green: module-loader and HELP-focused tests plus strict Clippy pass.

## Current item: mount-hidden DIR entries

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reported delta: a native entry covered by a deeper hidden/replacement mount
  is listed under the parent directory although the Windows path cannot be
  resolved.
- Task: require `DIR /B` entries to pass virtual-path visibility resolution.
- Red: a physical `/home` appeared as `home` under `C:\` despite `C:\home=`.
- Fix: resolve the shown directory and each child Windows path through the
  mount table before including a native directory entry.
- Green: the hidden mount test and existing DIR /B tests pass.
- Next action: widen another independently specified filesystem operation.

## Current item: single-pattern DEL wildcard

Spec: `specifications/08-command-catalogue-and-utilities/help/del.md`.
Status: **done**.

- Specification delta: one filename wildcard may delete matching regular files
  in one directory while skipping directory and symlink matches.
- Task: protect selection and aliases with disposable tests, then reuse the
  shared wildcard matcher.
- Red: wildcard DEL was rejected as unsupported before resolution.
- Fix: enumerate one directory, sort regular-file matches case-insensitively,
  skip directories/symlinks and delete silently; no regular matches preserve
  status 0.
- Green: wildcard alias selection and all prior single-file DEL tests pass.
- Next action: widen another independently specified filesystem command.

## Current item: DEL /F and /Q

Spec: `help/del.md`. Status: **done for accepted policy flags**.

- `/Q` maps to the current non-interactive policy; `/F` does not bypass Unix
  directory permissions. Other flags remain explicit open work.

## Current item: DEL /S

Spec: `help/del.md`. Status: **done**.

- `/S` recursively applies one filename pattern through mount-visible
  directories and never follows symlink directories.

## Current item: reject unsupported DIR options

Spec: `specifications/08-command-catalogue-and-utilities/help/dir.md`.
Status: **done**.

- Reported delta: `DIR /B /X` treats `/X` as a path and prints a path error.
- Task: require explicit option diagnostics before path resolution, preserving
  the supported `/B` position flexibility.
- Red: `DIR /B /X` produced `The system cannot find the path specified.`
- Fix: tokenize `/B` and the path independently; reject every other slash
  option before virtual path lookup.
- Green: the unsupported-option regression and existing DIR /B tests pass.
- Next action: resume the next filesystem command after the focused correction.

## Current item: Linux cmd-module loader prototype

Spec: `specifications/08-command-catalogue-and-utilities/11-native-prefixed-modules.md`
and the blocked HELP prerequisite. Status: **done on Unix, prototype only**.

- Scope: Linux/Unix `dlopen`/`dlsym` of an already recognized cmd module,
  resolving the existing marker and argumentless execute symbol, then
  returning its status. Do not design the future context/stream ABI, do not
  dispatch HELP, and do not expose arbitrary unrecognized files as loadable.
- Planned checks: baseline module/dos-directory focused suites; add an isolated
  test that loads the built `cmd.exe`, verifies execute status, rejects an
  unrecognized file, and checks replacement after unload; rerun the same
  suites plus clippy.
- Next action: establish the bounded baseline, then add the focused loader test.
- Baseline:
  `bash scripts/test-focused.sh --test dos_directory --test build_recovery
  --test invocation` passed: build_recovery 1/1, dos_directory 10/10,
  invocation 51/51.
- Red:
  `cargo test --offline --locked --test module_loader` failed because the
  loader module did not exist.
- Fix: add `module_loader.rs`, reject files unless `module_file::is_cmd`
  recognizes them, load with `dlopen(RTLD_NOW | RTLD_LOCAL)`, resolve the
  existing cmd execute symbol, call it, and close the handle through RAII.
- Green:
  the two loader tests pass: existing `cmd.exe` loads and returns 1; an
  unrecognized file and a replaced formerly-valid file are rejected with
  `InvalidData`. The bounded suite passed build_recovery 1/1, dos_directory
  10/10, invocation 51/51 and module_loader 2/2.
  Clippy completed with the existing module_file warning;
  `git diff --check` and rustfmt passed.
- Review: this proves Unix loading and unload/revalidation. It does not provide
  a generic command ABI, arguments/context/streams, dispatch, caching policy,
  Windows/macOS loading, or a HELP module.
- Next action: design a minimal versioned generic ABI and integrate one command
  dispatch in a separate step; HELP stays blocked until then.

## Current item: batch `FOR %%i`

Spec: `specifications/08-command-catalogue-and-utilities/help/for.md`.
Status: **done on Linux**.

- Windows/DOS evidence: batch files use `%%i` where the command line uses
  `%i`; the existing batch expansion layer already turns `%%` into `%` before
  command parsing.
- Scope: verify and repair the integration of that expansion with the FOR
  parser and execution for literal sets and compound bodies. Keep modifiers,
  wildcards, parenthesised bodies and all other batch-specific FOR behavior
  unchanged.
- Planned checks: baseline parser/session/reference/invocation suites; add a
  real `.bat` invocation case and confirm it is red if integration is missing;
  implement the smallest parser/expansion fix and rerun.
- Next action: establish the baseline, then add the batch integration test.
- Baseline:
  `timeout --kill-after=5s 180s bash scripts/test-focused.sh --test session
  --test command_line --test reference --test invocation` passed: command_line
  27/27, invocation 50/50, reference 10 plus 3 ignored, session 35/35.
- Verification result: no red test was produced because the new real `.bat`
  regression `batch_for_uses_double_percent_variables` passed immediately.
  Existing batch percent expansion already converts `%%` to `%` before FOR
  parsing, and FOR substitution is case-sensitive for `%i` versus `%I`.
- Fix: no implementation change was needed. The documented “Batch %%x
  unsupported” limitation was corrected.
- Green: the focused invocation test passed. The bounded runner passed
  command_line 27/27, invocation 51/51, reference 10 plus 3 ignored, and
  session 35/35.
  Clippy completed with the existing `src/module_file.rs:54` warning.
  `git diff --check` passed.
- Limits: only basic literal/compound `%%x` integration is verified here;
  modifiers and grouped/multiline bodies remain unsupported.
- Next action: continue with the next evidenced FOR behavior or another
  command family.

## Current item: `GOTO` outside a batch file

Spec: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`
(missing label, "`GOTO` outside a batch file"). Status: **done on Linux**.

- Windows 11: outside a batch file `goto nowhere & echo after` prints only
  `after` and leaves the error level at 0; `goto` without a label prints
  nothing and sets the error level to 1. `bat` prints an error for both.
- Scope: make both silent as measured; inside a batch file nothing changes.
- Planned checks: `bash scripts/test-focused.sh --test session --test
  invocation --test reference`; a session test first, which must fail.
- Red: `goto_outside_a_batch_file_is_silent` (`tests/session.rs`) gave
  `after\n[1]\n[1]\n` instead of `after\n[0]\n[1]\n`.
- Fix: `goto` in `src/interpreter/builtins.rs` returns silently outside a
  batch file and only sets the error level to 1 when the label is missing.
- Green: `bash scripts/test-focused.sh --test session --test invocation
  --test reference` passed (invocation 40, reference 10 plus 3 ignored,
  session 22 plus 1 ignored).
- Limits: measured with `cmd /c` only; no `tests/reference` case (it needs a
  command line, not a batch file). Clippy and rustfmt not run.
- Next action: `CALL :label` (not supported yet; needs call frames), then
  `IF`, `FOR`, echo-on display.

## Current item: `REM` directly followed by `&`

Spec: `specifications/07-command-interpreter-and-batch/10-windows-11-observations.md`
("Operators and `REM`"). Status: **done on Linux**.

- Windows 11: `cmd /c "rem&echo X"` prints nothing; `bat -c 'rem&echo X'`
  prints `X` because `starts_remark` (`src/command_line/words.rs`) only accepts
  a delimiter or newline after `rem`. `rem x&echo Y` already prints nothing.
- Scope: `rem` followed directly by `&` is a remark. Other operator characters
  directly after `rem` (`|`, `<`, `>`) were not measured and stay as they are.
- Planned checks: `bash scripts/test-focused.sh --test command_line`, then
  the suites that parse command lines (`session`, `reference`, `expansion`).
  A unit test in `tests/command_line.rs` first; it must fail before the fix.
- Red: `rem&echo X` parsed as `(& [rem] [echo X])` in `tests/command_line.rs`
  (`rem_keeps_the_rest_of_the_line`, cases `rem&echo X` and `@rem&echo X`).
- Fix: `starts_remark` also accepts `&` directly after `rem`.
- Green: `bash scripts/test-focused.sh --test command_line --test session
  --test reference --test expansion` passed (command_line 14, expansion 11,
  reference 10 plus 3 ignored, session 21 plus 1 ignored).
- Limits: no `tests/reference` case; the measurement was made with `cmd /c`
  on Windows 11 and not inside a batch file. Clippy and rustfmt not run.
- Next action: pick the next deviation from the Windows 11 findings (`IF`,
  `FOR`, `CALL :label`, echo-on display).

## Current step

Preserve the last command's error level and distinguish it from command success,
following observed Wine 10.0 behavior.
Status: **done on Linux**.

- Scope: expose `%ERRORLEVEL%` (including substring expansion), preserve it
  across commands such as `ECHO` and `SET`, and use command success separately
  for `&&`/`||` and session exit status. Leave `IF`, delayed expansion,
  other dynamic variables, and failed-redirection status out of scope.
- Approach: make `Session::status` private with accessors that update the
  dynamic variable; track command success separately; reset success at each
  command and set both values on failure. Start each pipeline component with
  status 0, and match Wine's `CD` success behavior.
- Planned checks: `bash scripts/test-focused.sh --test session --test
  reference --test invocation --test terminal --test expansion --test
  environment`; add a Wine 10.0 `errorlevel.bat` reference and session tests
  for command statuses, expansion timing, session exit status, and pipelines.
  Demonstrate the new cases failing before the fix, then run Clippy, host
  build, and `git diff --check`.
- Baseline: the six focused suites passed (session 17 passed plus 1 ignored,
  reference 5, invocation 23, terminal 12, expansion 8, and environment 25).
- Red: the Wine 10.0 reference and two ERRORLEVEL/operator session tests fail
  because the variable is not dynamic; the pipeline regression reports 7
  instead of 0 after a preceding exit-7 command. Wine records the eleven lines
  in `tests/reference/errorlevel.out`, including expansion before each whole
  command line and `%ERRORLEVEL:~0,1%`. A `||` fallback leaves error level 1;
  substring expansion immediately after status 9009 yields 9.
- Implementation: `Session::status` is private and its setter updates dynamic
  `%ERRORLEVEL%`; command success is tracked separately for operators. `ECHO`
  and `SET` preserve the error level, `CD` resets it to 0, `||` fallbacks set
  it to 1, and pipeline parts begin at 0. Added the Wine fixture and session
  regressions; updated the child-input test for preserved exit status.
- Green: `bash scripts/test-focused.sh --test session --test reference --test
  invocation --test terminal --test expansion --test environment` passed
  (session 21 passed plus 1 ignored, reference 6, invocation 23, terminal 12,
  expansion 8, environment 25). The offline locked host build passed.
- Clippy without `-D warnings` passed with the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning; strict Clippy
  stops on that same unrelated warning. `git diff --check` passed.
- `rustfmt --check` reports existing formatting differences in the touched
  source/tests and shared test helper. The new lines it flagged were formatted;
  no broad formatting sweep was applied.
- Risks and limitations: pipeline process exit statuses remain 8-bit on this
  platform, so a 9009 status crossing a pipe can arrive as 49. Windows was not
  tested; failed-redirection status remains out of scope.

## Previous step: parse a group after echo suppression

Parse a group after echo suppression (`@(...)`), as observed with Wine 10.0.
Status: **done on Linux**.

- Scope: recognize `@(`, spaced and repeated `@` prefixes, nested and
  multiline groups, and groups combined with operators, pipes and redirections.
  Preserve `@` in ordinary commands and remarks; do not add batch-line echo,
  IF, or `%ERRORLEVEL%` behavior.
- Approach: share `without_echo_suppression` between parsing and execution,
  and let the parser skip the prefix only when it introduces a group.
- Planned checks: `bash scripts/test-focused.sh --test command_line --test
  reference --test session --test invocation`; add parser tree/error/depth
  cases and a Wine 10.0 `groups.bat` reference. Then run Clippy, host build,
  and `git diff --check`.
- Baseline: the focused command-line, reference, session and invocation tests
  passed (13, 4, 17 passed plus 1 ignored, and 23 respectively).
- Red: the new parser checks failed for `@(` recognition, incomplete and
  over-depth groups; the new reference case failed to execute its groups.
  Wine 10.0 produced the nine lines recorded in `tests/reference/groups.out`.
- Implementation: moved `without_echo_suppression` to `command_line` for both
  parsing and execution. `Parser::unit` skips the prefixes only when the
  resulting command begins with `(`; ordinary `@` commands and remarks remain
  intact. Documented the group syntax and removed the obsolete `@(` limitation.
- Green: `bash scripts/test-focused.sh --test command_line --test reference
  --test session --test invocation` passed (14 parser, 5 reference, 17 session
  with 1 ignored, and 23 invocation tests).
- `timeout --kill-after=5s 120s cargo build --offline --locked` and
  `git diff --check` passed. Strict Clippy stops at the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Risks and limitations: a group's `@` is not retained in the current tree,
  which matters if batch-line echo is later implemented. Windows is not
  verified.

## Previous step: `-c` and `-k` in Bat's interpreter

Run `-c` and `-k` command text in Bat's own interpreter,
`specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done on Linux**.

- Scope: dispatch top-level `-c` and `-k` through the prompt interpreter in the
  same process. Cover command argument composition, multiline input, incomplete
  input, exit status, signals, terminal behavior, help, and specification text.
  Leave nested `cmd`, batch files, autorun, path translation, and `/bin/sh`
  fallback behavior out of scope.
- Approach: one command argument is literal text; quote appended arguments
  containing whitespace or metacharacters, reject quotes and line breaks that
  cannot be represented safely, and do not request continuation input for
  incomplete command text. For `-k`, continue with standard input unless the
  session ends.
- Planned checks: `bash scripts/test-focused.sh --test invocation --test
  terminal --test session --test environment --test dos_directory --test
  reference`; add regressions for interpreter builtins/expansion/operators,
  `-k` state and exit behavior, status truncation, invalid/incomplete text,
  quoted extra arguments, and PTY prompt/signal/terminal behavior. Then run
  focused tests, Clippy, host build, `scripts/test-pwsh-terminal.py`, and
  `git diff --check`.
- Behavioral compatibility note: callers relying on shell syntax in
  `bat -c`/`bat -k` will now use Bat syntax; document this change explicitly.
- Implementation: `interpreter::run` composes `-c`/`-k` arguments and sends the
  resulting bytes through `repl::run` and `read_and_run` in one `Session`.
  `-c` stops after that command text; `-k` continues with standard input unless
  the session ended. Interactive Ctrl+C protection is installed only for that
  continuation. The old shell wrapper is removed; direct programs and the
  executable-text `/bin/sh` fallback remain separate.
- Argument composition: the first command argument is literal command text;
  later arguments are appended with spaces and quoted when empty or containing
  whitespace/metacharacters. A double quote, CR or LF in a later argument is
  rejected. Multiline command text runs line-by-line; incomplete text at its
  end fails rather than prompting for continuation.
- Pre-fix red check: temporarily restored the original `HEAD` shell route.
  `bash scripts/test-focused.sh --test invocation` failed 8 of 23 tests,
  including Bat expansion/operators, `-k` state, invalid quoting and incomplete
  text; 15 passed. `bash scripts/test-focused.sh --test terminal` failed the
  two new `-k` prompt tests (the old route showed `$` instead of `PROMPT> `);
  the other 10 passed. The original route was then removed again.
- Green: `bash scripts/test-focused.sh --test invocation --test terminal
  --test session --test environment --test dos_directory --test reference`
  passed (invocation 23, terminal 12, session 17 passed and 1 ignored,
  environment 25, DOS directory 10, reference 4).
- `timeout --kill-after=5s 120s cargo build --offline --locked`,
  `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` (all
  four scenarios), and `git diff --check` passed. Strict Clippy stops at the
  existing `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Compatibility: callers depending on shell syntax in `bat -c`/`bat -k` must
  now invoke `sh -c` explicitly. Linux only; Windows, WSL, macOS and ARM remain
  untested.

## Previous step: requested signal status

Preserve the requested signal status when a child handles the signal and exits
normally, `specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done on Linux**.

- Scope: use the signal status already retained by `platform::end_requested`
  for direct programs and the temporary `-c`/`-k` shell routes; do not change
  syntax or normal child exit statuses.
- Planned checks: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation`; add bounded PTY cases for SIGHUP and SIGTERM with a ready
  child that traps the signal and exits 0, covering direct, `-c`, and `-k`.
  Verify ordinary exit and child-signal statuses remain unchanged; run
  `git diff --check` and formatter/linter checks when applicable.
- Baseline: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation` passed (invocation 19; session 17 passed and 1 ignored;
  terminal 10).
- Red: `bash scripts/test-focused.sh --test terminal
  requested_signal_status_survives_a_child_handler` failed before the fix:
  direct execution returned `0` after SIGHUP instead of `129`. The regression
  then collected the same incorrect `0` for all three routes after SIGHUP and
  SIGTERM, instead of `129` and `143` respectively.
- Implementation: `shell::run` now applies `platform::end_requested()` once
  after dispatching direct programs and the temporary shell routes. Without a
  recorded request, the original result, including errors and child statuses,
  is returned unchanged.
- Green: `bash scripts/test-focused.sh --test terminal
  requested_signal_status_survives_a_child_handler` passed (1 test); the full
  `bash scripts/test-focused.sh --test terminal --test session --test
  invocation` passed (invocation 19; session 17 passed and 1 ignored; terminal
  11). Existing checks in that run retain normal exit and child-signal statuses.
- `git diff --check` passed. `cargo fmt --all -- --check` remains blocked by
  formatting differences across the repository; targeted review found no
  formatter differences in the newly added code. `cargo clippy --offline
  --locked --all-targets -- -D warnings` stops at the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Linux only; Windows, WSL, macOS and ARM remain untested. Next action: select
  the next ready small specification step in a fresh iteration and retain these
  platform checks as pending.

## Previous step: redirected-stdin terminal restoration

Restore terminal settings when command stdin is redirected,
`specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done on Linux for redirected stdin with a controlling terminal**.

- Scope: keep a private descriptor for the controlling terminal in the parent
  terminal guard, so restoration still works when standard input is redirected.
  Preserve foreground and pipeline-copy checks; do not change command syntax or
  the temporary `-c`/`-k` routes.
- Planned checks: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation`; add PTY regressions for a redirected command followed by
  a waiting command and for a direct program with redirected `bat` stdin that
  is terminated by a signal. Check descriptor privacy, no-terminal behavior,
  and normal terminal restoration; run `git diff --check`.
- Baseline: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation` passed (invocation 19, session 17 passed and 1 ignored,
  terminal 8).
- Implementation: `TerminalGuard` opens `/dev/tty` outside pipeline copies,
  moves it with `keep_private`, and uses the private descriptor for foreground
  checks, process-group restoration and `termios` restoration. An unavailable
  controlling terminal/private descriptor remains a safe no-op; the existing
  helper uses `F_DUPFD_CLOEXEC` and descriptors starting at 10.
- Red: with the old stdin-only guard temporarily restored,
  `bash scripts/test-focused.sh --test terminal` failed the two new tests as
  expected (exit 101): after a redirected command or killed direct program the
  terminal remained raw/no-echo (`0 4 191 35376 …`) instead of its original
  settings (`1280 5 191 35387 …`); the other 8 terminal tests passed.
- Green: after the fix, `bash scripts/test-focused.sh --test terminal --test
  session --test invocation` passed (invocation 19, session 17 passed and 1
  ignored, terminal 10). `git diff --check` passed.
- Formatter: `cargo fmt --all -- --check` reports existing formatting
  differences across the repository. Targeted review found no remaining
  formatter differences in the new guard or redirected-input regression;
  unrelated existing formatting was not changed.
- Linux only. Windows, WSL, macOS and ARM remain untested. When `/dev/tty` is
  unavailable, there is no controlling terminal to restore. The next iteration
  should select the next ready small specification step and retain these
  platform checks as pending.

## Previous step: pipeline terminal restoration

Restore terminal settings after each completed pipeline before the next command,
`specifications/03-launcher-and-processes/03-processes-and-streams.md`.
Status: **done for a pipeline followed by a command on Linux**.

- Scope: keep a terminal guard in the parent around the complete pipeline,
  restoring settings before a following command on the same line. Do not change
  command syntax, flags or the temporary `-c`/`-k` routes.
- Planned checks: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation`; add an interactive PTY regression in `tests/terminal.rs`
  that changes terminal settings in a pipeline and then starts a waiting
  command on the same line; check that the waiting command sees restored
  settings and that the terminal is restored after the prompt exits.
- Implementation: `pipeline::run` captures terminal settings in the parent
  before starting pipeline parts and restores them after all parts are waited
  for. The regression observes the restored settings while the following
  command is waiting; the outer command-line guard still restores the terminal
  when the prompt returns.
- Baseline: `bash scripts/test-focused.sh --test terminal --test session
  --test invocation` passed (43 passed, 1 ignored).
- Red: `bash scripts/test-focused.sh --test terminal
  pipeline_restores_terminal_before_following_command` failed at the intended
  assertion: during the waiting command settings were `0 4 191 35376 …` rather
  than the original `1280 5 191 35387 …`.
- Verification: the focused regression passed (1 test), then
  `bash scripts/test-focused.sh --test terminal --test session --test
  invocation` passed (44 passed, 1 ignored). `git diff --check` and
  `timeout --kill-after=5s 120s cargo build --offline --locked` passed.
  `timeout --kill-after=5s 200s python3 scripts/test-pwsh-terminal.py` passed
  all four scenarios: direct `pwsh`, `bat pwsh`, `bat > bash > pwsh`, and
  `stty raw; bat pwsh`.
- Checks with existing repository blockers: `timeout --kill-after=5s 60s cargo
  fmt --all -- --check` reports formatting differences throughout untouched
  files; no broad formatting was applied. `timeout --kill-after=5s 120s cargo
  clippy --offline --locked --all-targets -- -D warnings` stops at the existing
  `src/module_file.rs:54` `chunks_exact_to_as_chunks` warning.
- Linux only; Windows, WSL, macOS and ARM are untested. This step does not
  change the `TerminalGuard` behavior for redirected stdin.
- Next action: in a fresh iteration, select the next ready small step from the
  specifications and progress history; retain platform verification as pending.

## Earlier step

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
- `cmd` and `command` are not handled yet; no `SET /A` or `SET /P`.
- Names differing only in case (`http_proxy`, `HTTP_PROXY`) share a lookup.
- `ECHO` and `SET` preserve the error level; `CD` resets it to 0. Output ends
  lines with LF; not verified.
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
- `!VAR!`, `FOR` variables and dynamic variables other than `%CD%` and
  `%ERRORLEVEL%` are not there yet.
- Substrings count Unicode characters; `cmd.exe` counts UTF-16 units, which
  differs outside the Basic Multilingual Plane.

Parser behavior not verified against a real `cmd.exe`:

- `&&` binds tighter than `||` (community knowledge; Microsoft does not say).
- `rem&x` splits at `&`, because `rem` must be followed by a delimiter.
- A newline right after `|`, `&&` or `||` is an error without `^`.

Parser limitations:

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

## Windows 11 measurements (specs only, no Rust changes)

- Scripts in `tests/windows/` (`forbidden-names.cmd`/`.ps1` are kept as a
  log; the user runs them on a Windows 11 VM and pastes the output).
- Results are in `specifications/07-command-interpreter-and-batch/10-*.md`
  and `11-*.md`, `08-command-catalogue-and-utilities/windows-11-dir-observations.md`
  and `06-virtual-paths-and-environment/09-windows-11-forbidden-names.md`.
  The specs 07/03-07, 08/02 and the help files for if, for, copy, del, move,
  ren, call, goto, shift, choice, chcp and dir have observation sections.
- The implementation deviates from these findings and has not been changed:
  echo-on display, `REM` swallowing `&`, `setlocal`/`shift` errors, a batch
  started without `call` not returning, `goto` outside a batch, `^!`,
  `call :missing` continuing the batch, errorlevel rules.
- Invalid or unexplained measurements are marked in the specs (del of a
  read-only file, `rd lvl1`, caret followed by an empty line).
- Design (not implemented, in 06/09): POSIX-profile names with forbidden
  characters are quoted; `|` escapes (`|*`, `|?`, `|\`, `|"`, `||`) only inside
  quotes; `""` also gives a literal quote; `.\c:` disambiguates a drive.
- Not measured: the actual WSL character mapping (WSL does not run on the VM).
- Next: implement these deviations (IF, FOR, `CALL :label`, MD/RD, COPY/MOVE/
  REN/DEL) following the `prompt.txt` workflow.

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

## Current item: Windows 11 batch echo display

- Status: done; 2/3 implementation attempts.
- Specification: `specifications/07-command-interpreter-and-batch/04-batch-and-flow-control.md`,
  observed Windows 11 profile 10.0.26200.10251 (also summarized in
  `specifications/07-command-interpreter-and-batch/11-windows-11-observations-round-2.md`).
- Scope: match the measured blank line before each displayed batch command and
  trailing space after its prompt and text; preserve `@` suppression and
  `ECHO OFF` state behavior.
- Isolation: `/home/bart/.copilot/session-state/dee465c7-6c2a-42e6-bb0e-c0d1546930ee/files/cmd-echo-isolation`
- Changes: `src/interpreter/repl.rs`, focused `tests/reference` fixture and
  registration, and the ECHO help page.
- Acceptance: focused reference case red before implementation, then the
  complete reference suite, existing called-batch echo regression, scoped
  rustfmt and diff checks on the promoted result.
- Isolated baseline (worktree at the path above): `bash
  scripts/test-focused.sh --test reference` passed (10 passed, 3 ignored).
  `bash scripts/test-focused.sh --test invocation` had 177 passed and one
  pre-existing failure, `dir_s_renders_detailed_sections_for_each_directory`;
  its hard-coded host path assertion does not pass in this runner environment.
  Running that test alone reproduced the same failure. It is unrelated to
  batch echo; keep it visible and do not alter it in this item.
- Baseline hashes: batch spec
  `aa923205fbcdf6f6a7b75091b9430705398558df02d8de0d79de9b2b9509133d`;
  Windows observation
  `34d7a1fe00d05c8928597c85e52fb199a9d20a0e40a748070d1d027f53f26b1d`;
  `repl.rs`
  `be31a9cfaf28082a25b4b04b65457301fc17cc9000bae36065d7cbe4a619d10d`;
  `tests/reference.rs`
  `ce562cd49d4391e8b818baad657103e6bc93e810930a5b57a9bbbf7873e4fdba`.
- Isolated test-registration hash before promotion:
  `9d6f59453c06b5faa77ec1d773f0848759c6f5152e9d4709dc76379bbca7689a`.
- Red test: `bash scripts/test-focused.sh --test reference
  windows_11_batch_echo_display_matches_the_recorded_output` failed as
  expected. Actual output lacked the measured leading empty lines and trailing
  display spaces; the assertion also confirms `@` suppression and subsequent
  `ECHO OFF` output behavior already match.
- Attempt 1: the focused acceptance command failed at compile time because the
  added line-feed byte array did not coerce to the slice type used by the
  concatenated display buffers. No test ran; fix this type mismatch in
  isolation and rerun the same acceptance command (attempt 2).
- Attempt 2: fixed the slice construction; the focused acceptance command
  passed (1 passed).
- Approved bundled isolated run: full reference suite passed (11 passed, 3
  ignored); `echo_is_inherited_by_called_batch_files` passed (1 passed);
  `rustfmt --edition 2021 --config skip_children=true --check src/interpreter/repl.rs`
  passed.
- Workspace-wide `cargo fmt -- --check` reports pre-existing formatting
  differences in unchanged `src/bin/bat.rs`; do not reformat unrelated code.
  Strict Clippy did not run because the isolated image lacks the
  `cargo-clippy` component for toolchain 1.100.1.
- Promoted verification, run as one user-approved bundled script:
  `bash /home/bart/.copilot/session-state/dee465c7-6c2a-42e6-bb0e-c0d1546930ee/files/run-batch-echo-checks.sh`.
  Full reference suite passed (11 passed, 3 ignored); existing
  `echo_is_inherited_by_called_batch_files` regression passed (1 passed);
  scoped rustfmt and `git diff --check` passed.
- Promoted hashes: `src/interpreter/repl.rs`
  `022c6fadf69d10b415ab643e767a29e0bd621303b027b7125d2a12e8adb06a5c`;
  `tests/reference.rs`
  `9d6f59453c06b5faa77ec1d773f0848759c6f5152e9d4709dc76379bbca7689a`;
  `echo_display.bat`
  `9b4ad878790dd340f5d197e7c46af8d2e3d32a61f925d5f619f99cde8ce8760e`;
  `echo_display.out`
  `e993c36ed45430b238d5225bc219d2c6d486cd7f378b3acda1045b0c1f2bce1c`.
- Corrected the relative link from ECHO help to its batch observation spec
  after the bundled checks; documentation-only change.
- Real Windows execution of the new fixture and strict Clippy remain
  unverified; Clippy is unavailable in the isolated toolchain image.
- Next action: start a fresh iteration by rereading this workflow and progress,
  then select the next eligible specification delta.

## Current item: DOSKEY F7 preserves prior terminal output

- Status: done on Linux; one implementation attempt.
- Specification: `specifications/08-command-catalogue-and-utilities/help/doskey.md`
  and `specifications/07-command-interpreter-and-batch/02-interactive-prompt.md`.
- Priority: continuation of the explicitly promoted user-observed DOSKEY F7
  correction. The Windows 11 screenshot shows the history picker below the
  current prompt while earlier terminal output remains visible.
- Scope: on the first F7 press, render the numbered picker without moving up
  and clearing prior terminal output; subsequent selection movement must still
  redraw the existing picker in place. Do not change colors or other F-key
  behavior in this increment.
- Evidence: in `src/interpreter/line_editor.rs`, `select_history` sets
  `history_menu_rows` before the first render, and `render_history_menu` treats
  any nonzero row count as an existing menu, moving upward and erasing to the
  end of the screen.
- Isolation: create a filesystem copy of the ECHO-verified isolated baseline
  under `/home/bart/.copilot/session-state/dee465c7-6c2a-42e6-bb0e-c0d1546930ee/files/cmd-doskey-f7-isolation`,
  excluding Git metadata and build output; do not use Git commands.
- Planned test: extend `tests/terminal.rs`'s real-Bat F7 PTY test to capture
  the initial render and assert it does not clear preceding output, then assert
  selection navigation clears only the already-open picker.
- Acceptance: one bundled, bounded PTY test run must show the old F7 behavior
  passes and the new assertion fails before the fix; after the fix, the focused
  F7 test and terminal suite pass.
- Existing baseline: the previously recorded Linux terminal suite passed
  40/40, including `prompt_f7_lists_history_and_moves_its_selection`; no
  F7/editor code has changed since that run.
- Isolation: used the listed filesystem copy; no Git commands were run.
- Red: in the isolation, `bash scripts/test-focused.sh --test terminal` ran
  41 tests; 40 passed and the new F7 scrollback test failed at the expected
  assertion because the first render emits the cursor-up/erase sequence.
  The existing F7 selection test and all other terminal regressions passed.
- Fix: reset `history_menu_rows` at the start of each prompt and record its
  count only after drawing the initial picker. Added `Terminal::expect_capture`
  and a real-Bat PTY regression covering first render, selection redraw and
  reopening F7 at a later prompt. The DOSKEY spec already documents preserving
  scrollback and redraw behavior.
- Isolated verification: the first terminal run passed 41/41, while scoped
  rustfmt found a line-wrapping difference in the new test helper. After
  correcting the formatting, the bundled terminal run passed 41/41 and scoped
  rustfmt passed.
- Promoted verification:
  `timeout --kill-after=5s 150s bash scripts/test-focused.sh --test terminal`
  passed 41/41; scoped
  `rustfmt --edition 2021 --config skip_children=true --check
  src/interpreter/line_editor.rs tests/common/mod.rs tests/terminal.rs`
  passed.
- Review: first F7 render now starts below the prompt without erasing prior
  output; later Up/Down redraw still clears the existing picker. Resetting the
  row count on each new prompt prevents stale picker state from clearing output
  on a subsequent F7 invocation. No unrelated editor behavior changed.
- Linux only; Windows terminal appearance was not tested. No full workspace
  suite or linter was run for this narrowly scoped PTY/editor change.
- SHA-256 after promoted verification:
  `src/interpreter/line_editor.rs`
  `e2503dc592d11f55571ab79c5c0911280290073e74d8003e8304e7048115effc`;
  `tests/common/mod.rs`
  `1f1e22c66b5dd33830917674f0a2e3465aa2b037097f5c24ffc16ea362a2d31a`;
  `tests/terminal.rs`
  `d5b870c7737c05e14a89387659362494095b0627bb2702922a83f84fb328eb7a`;
  `specifications/08-command-catalogue-and-utilities/help/doskey.md`
  `2c4a8ca2d69abef8d0b492c16f6beb2c7d935e6ceed4d3f48006920d309dd3d8`.
- Next action: in a fresh iteration reread this workflow and progress, then
  select the next eligible single step from the promoted TREE/DOSKEY findings
  using documented dependencies and priorities.
