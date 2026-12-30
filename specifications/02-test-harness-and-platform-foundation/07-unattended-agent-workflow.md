# Unattended implementation workflow

## Goal

Make the specifications executable as a durable multi-day engineering
workflow: an authorized agent selects the next ready, testable step,
implements it, runs bounded checks, records evidence and continues without
routine interactive confirmation. This describes a required workflow; it
does not claim that the current session can run for days, grant permissions,
or create Windows/macOS machines by itself.

## Workflow contract

1. Before implementation, establish dependencies across the existing
   testable steps, prerequisite platform access, the selected Rust design and
   reference evidence. Use small independently verifiable increments rather
   than assuming the directory order is a complete dependency graph.
2. Persist state in [PROGRESS.md](../../PROGRESS.md): step ID,
   dependencies, status, changes, exact verification commands, platform,
   results, artifacts, open decisions and next action. Checkpoint before
   expensive operations and after every completed step. A resumed agent
   inspects    actual files and evidence; it does not trust a status flag alone.
   Record the selected step as in progress, with its specification and
   planned checks, before modifying other project files.
3. Start each step in a new agent session with a clean context window. Read
   the durable progress and relevant evidence, then implement exactly one
   ready step. Encode each of its acceptance criteria as a
   reproducible bounded test or explicit evidence check before marking it
   complete. Run those checks and the relevant regression tests after every
   step, then continue automatically on success. Run affected integration
   tests; reference-machine tests are deferred for the current phase.
   Every test, operation that may block,
   readiness check and cleanup has an explicit deadline. For hard deadlines
   run tests in disposable isolated processes and terminate only their
   identified process trees. Capture reproducible diagnostics on failure.
4. On failure, use bounded retries and alternative approaches, then mark the
   step blocked with evidence; continue only independent ready steps. Do not
   mark missing tests, unavailable platforms or unsupported behavior as
   passed. Do not fake fixtures, weaken acceptance or silently skip failing
   checks to advance.
5. At milestones, run the applicable broader regression suite and retain an
   auditable record of known limitations. Within the active
   [command scope](../08-command-catalogue-and-utilities/README.md#implementation-order),
   prioritize Linux coverage of the DOS-present commands and flags, followed by Windows 95 additions and the
   remaining modern Windows target. Complete the required native Windows and
   macOS matrix as well. Final cross-platform completion requires defined
   end-to-end acceptance on all required platforms. Never declare completion
   solely because all locally runnable steps passed.

For individual commands and flags, use the detailed
[research, test, implementation and rollback loop](../08-command-catalogue-and-utilities/13-command-flag-workflow.md),
including its maximum of three implementation attempts per item.

## Execution and authorization prerequisites

- Choose an agent runner with sufficient session duration, restart/resume,
  durable state, logs and a real unattended execution mechanism. Model
  context compaction, process restart, machine reboot, runner limits and
  exhausted quotas explicitly. A long-running request or an agent plan alone
  does not guarantee uninterrupted execution.
- Preconfigure only the authorized project read/write scope, package and
  network access, and any machine provisioning or credentials through the
  runner's supported controls. Never bypass approvals or broaden permissions
  by editing security controls. If a needed authorization cannot be
  pre-granted, record the blocker and proceed with independent work.
- Use isolated, disposable test directories and, for destructive reference
  operations, a specifically authorized disposable guest. Do not apply
  guest-only permission to the host. Do not overwrite unrelated user work,
  expose credentials, or commit/publish changes without the required
  authorization.
- Provision native Windows and macOS execution as well as Linux before
  claiming full coverage. A preconfigured Windows VM or authorized hosted
  Windows runner can run ConPTY and CMD tests; DOS emulators are reference
  systems, not substitutes. macOS requires access to an appropriate macOS
  host or authorized runner. A cross-build is not a native execution test.
- Make reasonable decisions within the agreed specifications, without asking
  for routine confirmations. Record alerts, failures and decisions for
  later review. Only an actually blocking authorization, fundamental
  ambiguity or unsafe action may require user input; queue it while
  independent work continues. Do not equate this specification with a
  configured always-on runner or preapproved permissions.

## Acceptance

- A simulated interruption and restart resumes from persistent evidence and
  executes the next ready step without repeating completed destructive work.
- A deliberately hung test times out, is cleaned up within a bounded period,
  preserves diagnostics and does not kill unrelated or shared processes.
- An unavailable platform or denied permission creates a visible blocker,
  does not produce a false pass and does not prevent independent work.
- A multi-step dry run advances through at least three dependent steps with
  no routine prompt, records tests and artifacts, and reports final state.
- The dry run starts each step with a new agent session, without resuming
  the preceding conversation. A missing or invalid handoff stops the loop.
