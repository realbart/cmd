# 2.7 Unattended workflow: ordered tasks

Feature: [unattended agent workflow](07-unattended-agent-workflow.md).
These tasks are prerequisites for the blocked
[DOSKEY corrections](../08-command-catalogue-and-utilities/help/doskey.md#blocked-corrections).
No task here alone establishes the complete workflow acceptance.

1. **2.7.1 — Attempt-budget decision: done as a pure helper only.**
   `scripts/workflow_attempt_budget.py` rejects invalid counts and allows
   counts below three. `tests/test_workflow_attempt_budget.py` covers the
   boundaries; the promoted test and existing Wine regression passed on
   Linux in the isolated container. This helper does not persist or enforce
   the budget.
2. **2.7.2 — Project-owned isolated workflow test script: done on Linux.**
   Provide a reusable, bounded script for the budget tests and launcher
   regressions; register it in the aggregate suite. Preserve network and
   read-only filesystem isolation. Baseline: budget and Wine regression
   passed, four tests, on Linux. An isolated red test was drafted, but both
   runs were interrupted: no red result and no implementation attempt.
   The plan was to put the test and bounded script in the project, establish
   red and then implement without using a local model or disturbing existing
   workspace edits.
   2027-01-01: no implementation attempt in this session. The existing
   `scripts/test-focused.sh` writes container HOME, Cargo state and build output
   under `/tmp`; `scripts/test.sh` and `scripts/wine-reference.sh` invoke
   `mktemp`. The test agent reported that its session forbade those
   operations, including container `/tmp` and explicitly located `mktemp`.
   Consequently it could not run the prescribed tests. See the separate
   [test findings](07-workflow-test-findings.md); assess restrictions in the
   session doing the work and do not bypass isolation or network safeguards.
   Resume in the current session: baseline the existing container harness with
   `bash scripts/test-focused.sh --test version`. Add a focused launcher
   regression to the existing Rust test suite, run it red via
   `bash scripts/test-focused.sh --test workflow_test_runner`, then implement
   one fixed-scope Python workflow-test script. Verify the same regression and
   `bash scripts/test-workflow.sh` after implementation and promotion. The
   launcher must reject arguments, bound execution, propagate errors and use
   read-only, network-disabled container isolation.
   Current-session baseline: `bash scripts/test-focused.sh --test version`
   passed 2 tests in the existing isolated container.
   Red: `bash scripts/test-focused.sh --test workflow_test_runner` ran three
   tests, all failing at the explicit assertion that the workflow test script
   is missing. Test SHA-256:
   `7ab2bd5f4bfe3e1e8ca99cfcfeb59cfecbfe22e6e8fc3862b6e655018dcaa9ef`.
   Scoped `rustfmt --check` then found formatting differences in the test.
   After formatting only, the same red command again failed all 3 tests for
   the missing script. Accepted formatted test SHA-256:
   `c5474681c56257878f6f4f10f2af85d8846bfc6513b91a66810e9cab9b7123ec`.
   Attempt 1 added `scripts/test-workflow.sh` and registered it in
   `scripts/test.sh`. `bash scripts/test-focused.sh --test workflow_test_runner`
   passed 3 tests; `bash scripts/test-workflow.sh` passed the 3 budget tests;
   `bash scripts/test-focused.sh --test version` passed the 2 baseline tests.
   Scoped Rust formatting, shell syntax and `git diff --check` passed.
   The accepted test hash was unchanged; script SHA-256:
   `36d444b4b4d8451e7ed6cb833b6aebaefa3a414ca8275e9ccce2db925da2276b`.
   The full aggregate suite and non-Linux platforms were not run. This is a
   bounded test script, not the unattended command-workflow runner.
3. **2.7.3 — Durable attempt accounting: done as a standalone prerequisite on Linux.** Design and verify
   restart-safe, race-safe item/profile state and the three-attempt limit;
   failed items must not automatically become eligible on restart.
   - **2.7.3.1 — Pure attempt transitions: done on Linux.** A ready item with
     fewer than three consumed attempts can start the next attempt, consuming
     it before execution. A successful running attempt becomes done; a failed
     running attempt becomes ready if budget remains, otherwise failed.
     Running, failed and done items cannot be started again automatically.
     Reject invalid counts, results and transitions explicitly. This pure
     decision layer does not store state, reserve attempts atomically, execute
     items or enforce security.
     Baseline and red/green checks: `bash scripts/test-workflow.sh`; launcher
     regression: `bash scripts/test-focused.sh --test workflow_test_runner`.
     Add tests first and verify a meaningful red result; at most three
     implementation attempts. Persistent atomic storage and interruption
     recovery remain separate unfinished work.
     Baseline: `bash scripts/test-workflow.sh` passed 3 tests on Linux.
     Red: the same script ran 7 tests; the existing 3 passed and 4 failed
     because the two transition functions were absent. Accepted test SHA-256:
     `3c0b6280021cff1cea619e89b06676504000deff1d73575b8cdfa3b98710eb15`.
     Attempt 1: the same workflow script passed all 7 tests;
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3 tests.
     The accepted test hash was unchanged; implementation SHA-256:
     `e96fa13d5d10d86c9bc418ac8e29ad1aa36890f6a4f8e668e3b5f296ab791a8d`.
     `git diff --check` passed. Native Windows and macOS were not tested.
   - **2.7.3.2 — Atomic persistent state: done on Linux.** Build a standalone
     Python standard-library SQLite prerequisite, not a workflow executor,
     using a caller-supplied trusted private directory. Explicit initialization
     must never overwrite a file; opening missing or unknown-version state
     must fail rather than reset the budget. Registration is explicit and
     cannot reset an existing item/profile. Atomically claim and finish using
     the pure transition rules; finishing must match the attempt number, so a
     stale worker cannot complete a later attempt. A persisted running item
     is never automatically restarted. Test concurrent claims, stale finishes,
     exhaustion, distinct profiles, restart, abrupt interruption before and
     after commit, missing/existing files and unknown versions. Requeue and
     recovery of running work are not included.
     Use only isolated temporary test directories, with the project-owned
     `scripts/test-workflow.sh`; SQLite lock waits and the test process have
     explicit deadlines. Tests and implementation start in an isolated work
     area. Baseline, red and green: `bash scripts/test-workflow.sh`; also run
     `bash scripts/test-focused.sh --test workflow_test_runner` after
     promotion. Permit at most three implementation attempts.
     Baseline: `bash scripts/test-workflow.sh` passed 7 tests on Linux.
     Isolated red test: the same script in the session work copy ran 13 tests:
     7 passed and 6 failed explicitly because the store is absent. Test file
     SHA-256: `950fe45e1c3663a177fee98a72293f9fd8650e7a353c2657c405a96a3c0af0c7`.
     Attempt 1 passed 13 tests in the isolated copy. An additional regression
     then killed a claim after its SQLite update but before commit; the same
     isolated script passed all 14 tests. The original six red tests were
     retained; promoted test SHA-256:
     `165436dc5ba4ba4009f98fcc18c7d874bc214328e120fe594b53e18108bbd9f7`.
     After promotion, `bash scripts/test-workflow.sh` passed 14 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     Store SHA-256:
     `8dc493d40472044122ccc96230ea2adfb67d5638afe0107a4a1040456a34812b`.
     `git diff --check` passed. Native Windows and macOS were not tested.
     Review then replaced the waiting-claim test's fixed startup assumption
     with a bounded readiness signal; the same workflow script passed all
     14 tests again. Final test SHA-256:
     `39afaeeaed156974f1ce67a4e87825cb5ee32b1753de2abb0451c5bae020f5cd`.
     This prerequisite does not secure an untrusted directory, protect
     accepted tests, prove process cleanup, or establish safe promotion. Do
     not execute workflow items or claim runner acceptance.
4. **2.7.4 — Protected test gate: in progress.** Detect altered or skipped
   accepted tests and reject failed shared regressions as specified in the
   [command workflow](../08-command-catalogue-and-utilities/13-command-flag-workflow.md).
   - **2.7.4.1 — Discover separate workflow regressions: done on Linux.**
     Allow the existing isolated Python test script to discover files named
     `test_workflow_*.py` rather than only the attempt-budget file, so gate
     regressions can live in their own file. Preserve the existing deadline,
     read-only project mount, network isolation and error propagation. This
     is test infrastructure, not a protected gate or execution safeguard.
     First baseline `bash scripts/test-workflow.sh` and
     `bash scripts/test-focused.sh --test workflow_test_runner`; change the
     launcher regression to require the new fixed pattern, verify it fails
     for that reason, then change only the discovery pattern. Re-run both
     scripts and `git diff --check`; at most three implementation attempts.
     Baseline: `bash scripts/test-workflow.sh` passed 14 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     Red: the latter script passed 2 tests and failed the discovery assertion
     because `test_workflow_*.py` was absent from the container arguments.
     Test SHA-256:
     `418f56ed0741e3fbb2cf86cfb6a9165c73ce88855c8e1793d278b0459faf83a1`.
     Attempt 1 changed only the discovery pattern. The same launcher script
     passed all 3 tests, `bash scripts/test-workflow.sh` passed all 14 tests,
     and `git diff --check` passed. The test hash was unchanged; script
     SHA-256:
     `56b9580379e6ed1a71f422b0d2a3580f01f0a5b7fe6b4fa75b5c32df02cd30de`.
     Native Windows/macOS and the aggregate suite were not run.
   - **2.7.4.2 — Verify expected test results: done on Linux.** Add a standalone
     pure result checker. Given a caller-supplied trusted, nonempty list of
     unique test IDs and trusted result records, accept only exactly one
     passing result for each expected ID. Explicitly reject missing, extra,
     duplicate, skipped, failed or malformed results and malformed
     expectations. It does not execute tests, authenticate results, protect
     test files, or enforce the gate; those remain future prerequisites.
     Start with the existing workflow suite as baseline. Write focused
     regressions in a separate `tests/test_workflow_*.py`, run
     `bash scripts/test-workflow.sh` red, implement in an isolated work copy,
     then repeat the suite and `bash scripts/test-focused.sh --test
     workflow_test_runner` after promotion. At most three implementation
     attempts.
     Baseline: `bash scripts/test-workflow.sh` passed 14 tests on Linux.
     Isolated red: the same script ran 18 tests; the existing 14 passed and
     4 failed because the result checker was absent. Test SHA-256:
     `95d6863000789b300b2945801b1f53654e70835ae3a8452f7c85451f40317584`.
     Attempt 1 passed all 18 tests in the isolated copy. After promotion,
     `bash scripts/test-workflow.sh` passed 18 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     The test hash was unchanged; implementation SHA-256:
     `2e166b6e46f2b1ce30a0d4f052fa75def2aa97fe596efcfa782bc73f0c7690a9`.
     `git diff --check` passed. Native Windows/macOS and the aggregate suite
     were not run.
   - **2.7.4.3 — Verify accepted test snapshots: done on Linux.** Add a
     standalone checker for a trusted, nonempty mapping of test identifiers
     to lowercase SHA-256 digests and a caller-supplied mapping of identifiers
     to immutable byte snapshots. Require exactly the expected identifiers
     and reject malformed manifests, non-byte snapshots and changed bytes.
     This does not read files, protect a manifest or test process, eliminate
     time-of-check/time-of-use races, or enforce the runner gate.
     Baseline and red/green checks: `bash scripts/test-workflow.sh`; after
     promotion also run `bash scripts/test-focused.sh --test
     workflow_test_runner`. Test and implement in an isolated work copy,
     preserve all existing tests, and allow at most three implementation
     attempts. Next: baseline the existing scripts and write the red test.
     Baseline on Linux: `bash scripts/test-workflow.sh` passed 18 tests;
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     Isolated red: the workflow script ran 22 tests; the existing 18 passed
     and 4 failed because the checker is absent. Before accepting red, the
     malformed-manifest cases were strengthened to match snapshot keys so
     rejection cannot be caused merely by a mismatch. The same red result
     was reproduced; test SHA-256:
     `1c0d365d90b0dd42fd86abe5932e485bb33217ce7c788dd44f98e6e7f9b654ce`.
     Attempt 1 passed 22 tests in the isolated copy. After promotion,
     `bash scripts/test-workflow.sh` passed 22 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     The accepted test hash was unchanged; implementation SHA-256:
     `6ccfc9e9c78f6eaac5da8f20e20d362dd8effffb9043e078a9f1ee8a7ad64f94`.
     `git diff --check` passed. Native Windows/macOS and the aggregate suite
     were not run.
   - **2.7.4.4 — Collect unittest results: done on Linux.** Provide a
     standard-library `unittest.TestResult` implementation recording one
     outcome per test execution using its test ID. Record successes,
     failures, errors, skipped tests, expected failures, unexpected successes
     and failed subtests as distinct non-passing outcomes where applicable.
     Capture suite-level errors even when no test started, preserve duplicate
     IDs as duplicate records, and fail closed for unfinished tests. Verify
     the records with the existing result checker in focused regressions.
     This in-process collector cannot authenticate results against malicious
     tests or candidate code and does not provide a protected runner.
     Baseline, red and green: `bash scripts/test-workflow.sh`; after promotion
     also run `bash scripts/test-focused.sh --test workflow_test_runner`.
     Start tests and implementation in an isolated work copy and allow at
     most three implementation attempts. Baseline on Linux:
     `bash scripts/test-workflow.sh` passed 22 tests.
     Isolated red: the same script ran 27 tests; the existing 22 passed and
     five failed because the collector is absent. Accepted test SHA-256:
     `3083e49fb79b1e88ce3d80c6871175bc32b92aece7712dcf75a1051d440debf2`.
     Attempt 1 passed 27 tests. Review found that a result requested after
     `addSuccess` but before `stopTest` could incorrectly pass. Additional
     assertions for this and distinct failure statuses produced a meaningful
     red result: 26 passed and one failed because no error was raised.
     The strengthened test SHA-256 is
     `8640d99d8879b6719ba5fe171a1538f4b90760cd23e91c8427745c1d6ecfa922`.
     Attempt 2 passed all 27 isolated tests. After promotion,
     `bash scripts/test-workflow.sh` passed 27 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     The strengthened test hash was unchanged; collector SHA-256:
     `bfbba396299f90560617ed5d75280f727901bdccb34645252bea57991a611764`.
     `git diff --check` passed. Native Windows/macOS and the aggregate suite
     were not run.
   - **2.7.4.5 — Stage verified test snapshots: done on Linux.** Integrate the
     existing snapshot verifier with disposable staging under a caller-supplied
     trusted private directory. Verify the complete manifest before writing;
     accept only slash-separated relative identifiers without empty, dot, dot-dot,
     backslash, colon or NUL components. Materialize exact bytes in a fresh
     private directory and remove only that directory on normal exit or
     exception. Reject conflicts and invalid data explicitly. Baseline, red
     and green: `bash scripts/test-workflow.sh`; after promotion also run
     `bash scripts/test-focused.sh --test workflow_test_runner`. Test and
     implement in an isolated work copy, at most three attempts.
     Staging is not a security boundary: do not expose this directory to
     untrusted code until a separate read-only mount and trusted test runner
     exist. It does not authenticate execution or protect results.
     Linux baseline: `bash scripts/test-workflow.sh` passed 27 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     Isolated red: the workflow script ran 32 tests; the existing 27 passed
     and 5 failed because staging is absent. Accepted test SHA-256:
     `22a9f9fce71b46a0184b887ab43c5bff65faee83ece47d46a1e6e8561049ba61`.
     Attempt 1 passed 32 tests in the isolated copy. After promotion,
     `bash scripts/test-workflow.sh` passed 32 tests and
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
     The accepted test hash was unchanged; implementation SHA-256:
     `241adc3ae3e035d1c10809cc50f157557e525a2e177ef4cff70ed9f807e183ba`.
     `git diff --check` passed. Native Windows/macOS and the aggregate suite
     were not run.
   - **2.7.4.6 — Read-only staged-test mount: done on Linux.** Establish a
     bounded Linux integration probe that stages verified bytes and uses the
     existing rootless Podman image to check that a read-only bind mount
     denies overwrite, creation and deletion, while host snapshots remain
     unchanged. Network access must be disabled and cleanup limited to the
     probe's own temporary directory and container. Provide a repeatable
     project script; use `bash scripts/test-focused.sh --test
     workflow_test_runner` for a red launcher regression, then the new script
     for the real probe. No arbitrary commands or mounts are accepted from
     arguments. Three implementation attempts maximum.
     This verifies only a mount property, not authentication of results or
     safe execution of candidate code in the same process as trusted tests.
     Linux baseline: `bash scripts/test-focused.sh --test workflow_test_runner`
     passed 3 tests.
     Isolated red: the same launcher suite passed 3 and failed the new
     assertion because the probe script was absent. The real mount probe was
     then added before implementing its launcher. Launcher-test SHA-256:
     `b07e223cceb8086c02b194461517007aec5295c68dab766dbc2c0df67e3ff850`;
     mount-probe SHA-256:
     `4d0a73e1bf533ccfc028477a56f4eddf16660fabedd8114b4e087a545688ef94`.
     The first attempt passed the real mount probe and all 4 launcher tests.
     `rustfmt --check` found a formatting-only difference in the added
     launcher test. After formatting, the script was temporarily withheld in
     the isolated copy and the same missing-script red result was reproduced;
     after restoring it both checks passed again. Formatted test SHA-256:
     `c208e6d0031694b77b85be65205bb8493f830aeb3e55da989f9a5816cb720bbb`.
     After promotion, `bash scripts/test-workflow-boundary.sh` passed its
     actual Podman probe; `bash scripts/test-focused.sh --test
     workflow_test_runner` passed 4 tests and `bash scripts/test-workflow.sh`
     passed 32 tests. Both accepted test hashes were unchanged. The bounded
     script was registered in `scripts/test.sh`; its SHA-256 is
     `21475bc93fa997808f502b3757e3bbeee2d79d35d53057c856653379e0f34e46`.
     Scoped `rustfmt --check` and `git diff --check` passed. The aggregate
     suite and native Windows/macOS were not run.
   - **2.7.4.7 — Protected Rust command-test execution: open.** The current
     invocation tests use `tests/common/mod.rs` to launch the Cargo-built
     `bat` directly; the in-process Python collector does not observe these
     Rust tests. A read-only test mount by itself does not authenticate a
     result produced in the same execution boundary as candidate code.
     Establish a trusted test-harness build and result channel separate from
     candidate execution, including the candidate's file fixtures and
     command modules. The eventual acceptance must reject altered or skipped
     tests, forged results, shared-regression failures and timeouts, while
     preserving pre-existing work. Prove process isolation and bounded
     cleanup before applying this gate to command changes; do not treat the
     existing Python helpers or mount probe as that proof.
     - **2.7.4.7.1 — Rust harness candidate-path evidence: done on Linux.**
       In a disposable Cargo target directory, build the existing invocation
       harness, run a passing test, then put a controlled wrapper at its
       Cargo-built `bat` path and rerun that same test. The wrapper must
       record that it was invoked and forward to the original binary.
       Preserve the workspace, use offline builds, and bound everything via
       `bash scripts/test-focused.sh --test workflow_test_runner`. Test first
       in an isolated work copy and repeat after promotion. This checks an
       existing harness property, not malicious-code isolation, authenticated
       results, or the protected gate.
       Baseline on Linux: `bash scripts/test-focused.sh --test
       workflow_test_runner` passed 4 tests.
       An initial isolated probe reran Cargo after substituting the candidate;
       it failed because Cargo rebuilt `bat` and replaced the wrapper. Running
       the already-built harness directly instead exercised the wrapper and
       passed. No product implementation was changed or red fix claimed.
       After promotion, `bash scripts/test-focused.sh --test
       workflow_test_runner` passed 5 tests, `bash scripts/test-workflow.sh`
       passed 32, and `bash scripts/test-workflow-boundary.sh` passed 2.
       Test SHA-256:
       `73df9149e5b5a470b878a965a357676b8fbeb9ce7bd3bb429a72ae516cf97158`.
       Scoped Rust formatting and `git diff --check` passed. Native
       Windows/macOS and the aggregate suite were not run.
     - **2.7.4.7.2 — Isolated Rust harness bridge evidence: done on Linux.**
       In a disposable, offline build directory, compile the existing Rust
       invocation test from a read-only project mount. Run the prebuilt
       harness in one network-disabled container and a fixed synthetic
       candidate in another, joined only through a private, fixed-purpose
       host bridge. Run one existing invocation test with a passing synthetic
       result and separately with forged output and a wrong exit status; both
       negative cases must fail. All containers and bridge operations need explicit
       deadlines and cleanup by exact IDs. Add a repeatable regression to
       `bash scripts/test-workflow-boundary.sh`; test first in an isolated
       copy and rerun after promotion.
       This is a fixed synthetic feasibility probe, not an unrestricted
       runner or proof that arbitrary candidate code, real commands,
       fixtures, terminal tests, or results are protected.
       Linux isolated-copy baseline: `bash scripts/test-workflow-boundary.sh`
       passed both existing probes. The same project script passed 2 before
       the step was started. Implement the fixture only after the new
       regression fails because that fixture is absent.
       Isolated red: the same script passed the 2 existing probes and
       errored on the new third test with `ModuleNotFoundError` for
       `workflow_rust_bridge_fixture`. The fixture is test-only.
       The first isolated probe passed; review separated the two negative
       cases and removed host writes into container-produced build artifacts.
       Final `bash scripts/test-workflow-boundary.sh` passed 3 tests in both
       the isolated copy and the project. Its Rust harness accepted exit 7
       with empty output, and rejected separately a forged success line with
       exit 7 and an empty-output exit 0. The synthetic candidate checked
       that the bridge socket was absent in its container. The script's
       outer deadline is now 180 seconds for build, three isolated runs and
       cleanup. `bash scripts/test-workflow.sh` passed 32 tests;
       `bash scripts/test-focused.sh --test workflow_test_runner` passed 5;
       `bash -n scripts/test-workflow-boundary.sh` and `git diff --check`
       passed. SHA-256: test
       `400251d79d5831abb13d1c57e82c369b86c9326965151f847d0bc344435d61e6`;
       fixture `5650b620599bd3c3b59112f8613eff17c380dca3e0b210bb535665c06e2c4001`;
       runner `cdd5ea768ef6aa67fdb37a7a4ed252819b2d728cbcd12ee41f5e7ef8ec17ed92`.
       Native Windows/macOS and the aggregate suite were not run.
     - **2.7.4.7.3 — Bounded POSIX process output: done on Linux.**
       Add a standalone helper that reads a caller-owned direct child's
       separate stdout and stderr together under one byte limit and one
       deadline. Preserve binary output and exit status; explicitly fail
       when either limit is exceeded, kill and reap only that direct child
       on collection failure, and retain bounded partial diagnostics. Reject
       invalid configuration rather than silently changing the limits.
       Test exact-limit and over-limit output on both streams, ordinary
       nonzero exit, a hung child and a child that closes both pipes before
       hanging. Test first in a disposable copy using
       `bash scripts/test-workflow.sh`; after promotion rerun that script,
       `bash scripts/test-workflow-boundary.sh` and
       `bash scripts/test-focused.sh --test workflow_test_runner`.
       Maximum three implementation attempts. This helper does not launch a
       candidate, isolate a process tree, clean a container, verify test
       results or make the synthetic bridge safe for real candidates.
       Isolated Linux baseline: `bash scripts/test-workflow.sh` passed 32
       tests. The project passed the same 32 immediately before this step.
       Isolated red: the same script ran 39 tests; the existing 32 passed
       and the 7 new tests failed because the helper is not implemented.
       Attempt 1 passed all 39. Review added checks for simultaneous large
       streams and a continuously writing child, plus explicit caller
       ownership on invalid arguments.
       Final `bash scripts/test-workflow.sh` passed 41 tests in the isolated
       copy and in the project; `bash scripts/test-workflow-boundary.sh`
       passed 3 and `bash scripts/test-focused.sh --test
       workflow_test_runner` passed 5 after promotion. `git diff --check`
       passed. SHA-256: test
       `645acf1246a010b15639b8816627f62f8e7950c29b52660f9f687761df0c34fc`;
       helper `854678b5d706c3f5db0a81ae3cc0ad387c0df3ae5e94c29c5aa09bbc455ac7b4`.
       The helper consumes and closes the direct child's exclusive pipes;
       invalid arguments leave the child untouched. Linux only was tested;
       native Windows/macOS and the aggregate suite were not run.
     - **2.7.4.7.4 — Bounded synthetic bridge output: done on Linux.**
       Integrate the direct-child output collector into the test-only
       container bridge, retaining exact-ID container cleanup. A fixed
       synthetic candidate that floods output must be cut off, its
       container removed, the selected Rust test rejected and an unrelated
       sentinel left running. Bound build and harness output as well.
       Baseline and acceptance use `bash scripts/test-workflow-boundary.sh`;
       after promotion rerun `bash scripts/test-workflow.sh` and
       `bash scripts/test-focused.sh --test workflow_test_runner`. Test first
       in an isolated copy and allow at most three implementation attempts.
       This remains a fixed synthetic probe, not permission to run arbitrary
       candidates or a complete protected gate.
       Isolated Linux baseline: `bash scripts/test-workflow-boundary.sh`
       passed 3 probes. The project passed the same 3 immediately before
       the step.
       An initial proposed regression errored on a missing fourth return
       value, which is not behavioral evidence. Replaced it with a real
       bounded 8192-byte synthetic producer. The same script then passed
       the 3 prior probes and failed because `OutputLimitExceeded` was
       not raised; its container timed out and was cleaned up.
       Attempt 1: the output limit fired, but both new checks errored because
       the container ID file was absent when inspected after `--rm`.
       `timeout --kill-after=2s 10s podman ps --all --filter
       ancestor=localhost/bat-ai-agent:1 --format '{{.ID}} {{.Status}}
       {{.Command}}'` subsequently listed no containers. This is not
       exact-ID cleanup evidence; retry without automatic removal and retain
       the ID for explicit cleanup and verification.
       Attempt 2 passed all 4 probes after separating container creation
       from attached execution and retaining the exact ID before starting.
       Review added recovery from a missing ID file using that retained ID.
       The final isolated and promoted `bash scripts/test-workflow-boundary.sh`
       each passed 4 probes. Fault injection removed the ID file and verified
       recovery separately by retained ID and unique label, exact-ID container
       removal, and an unaffected sentinel. The existing Rust invocation test
       rejected the synthetic output flood. After promotion
       `bash scripts/test-workflow.sh` passed 41 tests and
       `bash scripts/test-focused.sh --test workflow_test_runner` passed 5.
       `bash -n scripts/test-workflow-boundary.sh` and `git diff --check`
       passed. The outer deadline is now 480 seconds for the additional
       bounded create, execution and cleanup phases. SHA-256: probe
       `3a0412fe6532e503c3b293d1857efde3663b1c2e4f15ece7ae2ec52deac5e0d3`;
       fixture `d6c74f923c6b788ee10a74a17cbe956f73d92981440a826a2f430083ceabe216`;
       runner `eed94f7c17ee1e9fd445a340518d6bb35b45a16779e099f04978c9f70a5bffa8`.
       Native Windows/macOS and the aggregate suite were not run.
     - **2.7.4.7.5 — Synthetic candidate resource limits: in progress.**
       In the test-only bridge, constrain each synthetic candidate with
       explicit memory, swap, process-count and CPU limits. Verify the values
       inside its private cgroup namespace rather than accepting flags alone.
       Preserve the separate trusted harness, bounded streams and exact-ID
       cleanup. Start with a behavioral red probe against the existing
       unconstrained synthetic candidate, then implement in a disposable copy
       with at most three attempts. Baseline and acceptance use
       `bash scripts/test-workflow-boundary.sh`; after promotion rerun
       `bash scripts/test-workflow.sh` and `bash scripts/test-focused.sh
       --test workflow_test_runner`. This is Linux-only feasibility evidence,
       not a general sandbox or permission to run real candidates.
       Local `timeout --kill-after=2s 10s podman info --format
       '{{.Host.CgroupsVersion}} {{.Host.CgroupManager}}'` reported
       `v2 systemd`; the corresponding `{{json .Host.CgroupControllers}}`
       query listed cpu, memory and pids. Isolated baseline:
       `bash scripts/test-workflow-boundary.sh` passed 4 probes.
5. **2.7.5 — Isolated work and safe promotion: open.** Verify item-local
   isolation, preservation of pre-existing edits, promotion, post-promotion
   tests and safe rollback or an explicit blocker.
6. **2.7.6 — Interruption and multi-step acceptance: open.** Verify the
   restart, timeout cleanup, unavailable-platform and multi-step dry-run
   criteria in the parent feature. Do not mark the runner ready until all
   applicable acceptance evidence exists.
   - **2.7.6.1 — Container timeout cleanup evidence: done on Linux.** Extend
     the existing bounded mount-probe test with a disposable container that
     announces readiness and deliberately hangs. Verify the container deadline
     terminates it, its exact container ID no longer exists, and a separately
     started sentinel process is unaffected. Cleanup may target only the
     probe's own container ID and sentinel PID. Baseline and acceptance:
     `bash scripts/test-workflow-boundary.sh`; after promotion run
     `bash scripts/test-focused.sh --test workflow_test_runner` and
     `bash scripts/test-workflow.sh`. Test in an isolated work copy first.
     This checks an existing Podman primitive, not workflow-runner timeout
     enforcement or protection of arbitrary escaped processes.
     Linux baseline: `bash scripts/test-workflow-boundary.sh` passed 1 test.
     The new isolated probe passed without product changes. Strengthening its
     timeout assertions exposed that this Podman client returns 255 and its
     stopped container reports exit code -1, rather than a signal-derived
     code. Two diagnostic expectations failed; inspecting the state showed
     `exited`, not running, no OOM and no error. The final regression checks
     the observed state, readiness, elapsed bound, exact-ID cleanup and the
     independent sentinel instead of assuming a signal code.
     After promotion, `bash scripts/test-workflow-boundary.sh` passed 2 tests,
     `bash scripts/test-focused.sh --test workflow_test_runner` passed 4 and
     `bash scripts/test-workflow.sh` passed 32. No implementation attempt was
     made. Final probe SHA-256:
     `7a79ca70cd528ee7b2b76ed649b74daa2b52c104d939b48363f7d47f273eb7b3`.
     `git diff --check` passed. Native Windows/macOS and the aggregate suite
     were not run.

Older work and verification details are retained in the
[deferred progress archive](../deferred/progress-before-feature-handoff.md);
consult relevant entries only when needed.
