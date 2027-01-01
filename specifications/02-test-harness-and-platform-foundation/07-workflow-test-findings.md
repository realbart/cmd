# Unattended workflow test findings

Feature: [unattended workflow](07-unattended-agent-workflow.md).

## New-agent prompt test, 2027-01-01

- **Observed:** a new agent read the handoff, marked task 2.7.2 blocked and
  continued to a daemon-removal evidence check. The Linux PowerShell terminal
  script passed, including execution through the existing `bat` binary and a
  nested bash/PowerShell case. It did not establish terminal restoration or
  native Windows/macOS behavior.
- **Agent-session limitation:** that agent reported its session prohibited
  writes to `/tmp`, including inside a private container, and prohibited
  `mktemp` even with an explicit isolated location. It did not run the
  affected workflow tests. This is evidence about that agent's session, not
  proof that the same restriction applies to every future session.
- **Next:** assess the available session's restrictions before choosing a
  bounded, isolated test runner. Complete the interrupted red gate and record
  the result under [task 2.7.2](07-unattended-agent-workflow-tasks.md).
- **Limit:** this is not evidence that the unattended runner or the required
  multi-step restart acceptance is complete.

## Current-session container harness baseline

- `bash scripts/test-focused.sh --test version` passed 2 tests on Linux in the
  existing read-only, network-disabled test container.
- This establishes the existing Rust test harness works in this session; it
  does not establish that the unfinished workflow test script exists or that
  any workflow-runner acceptance criterion has passed.
- The new project-owned launcher regression ran via
  `bash scripts/test-focused.sh --test workflow_test_runner` and failed all
  three tests at the intended assertion: the workflow test script is missing.
  No implementation attempt had run at that point.
- After a formatting-only correction and repeat of that red gate, attempt 1
  passed the same 3 launcher tests. `bash scripts/test-workflow.sh` passed
  3 budget tests, and `bash scripts/test-focused.sh --test version` passed
  the 2 baseline tests again. These checks ran on Linux; the full aggregate
  suite and native Windows/macOS were not tested.

## 2.7.3.1 Attempt transitions

- Baseline `bash scripts/test-workflow.sh`: 3 passed.
- Red after adding tests: 3 passed and 4 failed because the transition
  functions were missing.
- Attempt 1: the same script passed all 7 tests; the existing launcher
  regression passed 3 tests. The pure functions do not persist or enforce
  state, and no restart or concurrency acceptance has been demonstrated.

## 2.7.3.2 Atomic persistent state

- Baseline: `bash scripts/test-workflow.sh` passed 7 tests. In the isolated
  work copy, six new tests failed because the store was absent; the seven
  existing tests passed.
- Attempt 1 passed those tests, then a seventh test confirmed rollback after
  an update but before commit. The isolated suite passed 14 tests.
- After promotion, `bash scripts/test-workflow.sh` passed 14 tests and
  `bash scripts/test-focused.sh --test workflow_test_runner` passed 3.
- These Linux tests do not establish native Windows/macOS behavior, safe use
  in an untrusted directory, runner isolation or unattended acceptance.

## 2.7.4.1 Workflow regression discovery

- Baseline: 14 workflow tests and 3 launcher tests passed.
- Red: the launcher suite failed only because the new discovery pattern was
  missing. Attempt 1: the same launcher suite passed 3 tests and
  `bash scripts/test-workflow.sh` passed 14. The tests ran on Linux; the
  aggregate suite and native Windows/macOS were not run.

## 2.7.4.2 Expected test results

- Baseline: `bash scripts/test-workflow.sh` passed 14 tests. Isolated red:
  the original 14 passed and four new tests failed because the checker was
  missing.
- Attempt 1 passed 18 tests in the isolated copy. After promotion, the same
  workflow script passed 18 tests and the launcher regression passed 3.
- These are checks of trusted caller-supplied records only: they do not
  demonstrate protected files, authentic results, a running gate or unattended
  acceptance. Native Windows/macOS and the aggregate suite were not tested.

## 2.7.4.3 Test snapshot integrity

- Baseline: `bash scripts/test-workflow.sh` passed 18 tests; the launcher
  regression passed 3. Isolated red: the original 18 passed and four new
  tests failed because the snapshot checker was missing.
- Attempt 1 passed 22 isolated tests. After promotion the workflow script
  passed 22 tests and the launcher regression passed 3.
- These checks use caller-supplied bytes and trusted digests. They do not
  protect the manifest, authenticate test execution, prevent file races, or
  establish unattended workflow acceptance. Native Windows/macOS and the
  aggregate suite were not tested.

## 2.7.4.4 Unittest result collection

- Baseline: `bash scripts/test-workflow.sh` passed 22 tests. Isolated red:
  five new tests failed because the collector was missing.
- Attempt 1 passed 27 tests. Review exposed a possible false pass between
  `addSuccess` and `stopTest`; an added regression failed for that reason.
  Attempt 2 passed all 27 tests. After promotion the workflow script passed
  27 tests and the launcher regression passed 3.
- These are in-process records, not an authenticated or protected test gate.
  Native Windows/macOS and the aggregate suite were not tested.

## 2.7.4.5 Verified test staging

- Baseline: `bash scripts/test-workflow.sh` passed 27 tests and the launcher
  regression passed 3. Isolated red: five new tests failed because staging
  was missing.
- Attempt 1 passed 32 tests in the isolated copy. After promotion the same
  workflow script passed 32 and the launcher regression passed 3.
- Staging requires a caller-supplied trusted private directory and is not
  exposed to untrusted code. Read-only mounting, authenticated execution and
  protected results are not established. Native Windows/macOS and the
  aggregate suite were not tested.

## 2.7.4.6 Read-only staged-test mount

- Baseline: `bash scripts/test-focused.sh --test workflow_test_runner`
  passed 3 tests. Isolated red: the same suite failed its new assertion
  because the probe script was missing.
- Attempt 1 passed the real Podman read-only mount probe and the launcher
  suite. The formatting-only launcher-test change was rechecked red and green.
- After promotion, `bash scripts/test-workflow-boundary.sh` passed one real
  mount probe, the launcher suite passed 4 tests and
  `bash scripts/test-workflow.sh` passed 32 tests.
- This establishes the tested mount behavior on Linux only. It does not
  authenticate results, isolate candidate code from a trusted harness, or
  establish the protected gate. The aggregate suite and native Windows/macOS
  were not tested.

## 2.7.6.1 Container timeout cleanup

- Baseline: `bash scripts/test-workflow-boundary.sh` passed 1 test. The new
  isolated timeout test passed without changing a product implementation.
- Two subsequent diagnostic assertions exposed a limitation: this Podman
  client returned 255 and the stopped container reported exit code -1, not a
  signal-derived status. The probe observed readiness, a bounded delay,
  stopped/non-OOM container state, removal by exact container ID and an
  unaffected separate sentinel. The signal or timeout cause cannot be
  authenticated solely from the reported exit code.
- After promotion, `bash scripts/test-workflow-boundary.sh` passed 2 tests,
  the launcher suite passed 4 and the workflow suite passed 32. This is not
  proof of workflow-runner timeout enforcement or cleanup of escaped
  processes. Native Windows/macOS and the aggregate suite were not tested.
- **Open:** the eventual runner needs its own trustworthy timeout
  classification and cleanup evidence; it must not treat -1 or 255 alone as
  proof of a timeout.

## 2.7.4.7.1 Rust harness candidate path

- Baseline: `bash scripts/test-focused.sh --test workflow_test_runner`
  passed 4 tests. In a disposable Cargo target directory, rerunning Cargo
  after substituting a candidate wrapper failed to exercise that wrapper:
  Cargo rebuilt and replaced it.
- Running the already-built invocation harness directly instead exercised
  the controlled wrapper and passed the selected test. After promotion the
  launcher suite passed 5 tests, the workflow suite 32 and the boundary
  suite 2. No product implementation was changed.
- **Open:** this does not isolate a malicious candidate from the harness,
  authenticate results, validate all command tests, or establish the
  protected gate. The test discovers the harness through Cargo's current
  human-readable output; toolchain format changes may require updating it.

## 2.7.4.7.2 Separate synthetic candidate

- `bash scripts/test-workflow-boundary.sh` passed 3 tests on Linux. One
  selected Rust invocation test ran in a container and received the result
  of a fixed synthetic candidate from a separate container through a
  fixed-purpose host bridge. Both a forged output line with the expected exit
  status and an incorrect exit status with empty output failed that test.
- **Open:** the probe runs no real candidate and is not a protected runner.
  Its output limit is now exercised by 2.7.4.7.4, but accepted test snapshots,
  arbitrary streams and fixtures, authenticated full-suite results and
  general resource isolation remain unproven.

## 2.7.4.7.3 Bounded process output

- `bash scripts/test-workflow.sh` passed 41 tests on Linux, including
  separate and combined stream limits, partial diagnostics, continuously
  writing and hung children, and a separate unaffected sentinel.
- **Open:** the helper collects only an already-started direct child and
  does not clean up descendants or containers. The synthetic bridge now
  supplies its own exact-ID cleanup; this is not a general runner.

## 2.7.4.7.4 Bounded synthetic bridge

- `bash scripts/test-workflow-boundary.sh` passed 4 tests on Linux. Output
  beyond 4096 bytes was rejected, the actual Rust harness failed on a
  synthetic flood, and exact-ID container removal was verified. Fault
  injection covered recovery of a missing ID file via the retained ID and
  unique probe label; an unrelated sentinel remained alive.
- **Open:** real candidates, general input/fixture transfer, resource limits,
  accepted snapshot authenticity and full-suite result authentication have
  not been established. The probe must not be used as a protected runner.
