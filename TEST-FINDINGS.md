# Open test findings

Read the linked feature findings when taking up an item; resolved details stay
with the feature rather than accumulating in this index.

- [DOSKEY F7 appearance](specifications/08-command-catalogue-and-utilities/help/doskey-test-findings.md):
  first-column color and prompt/list placement mismatches; blocked on workflow
  safeguards.
- [New-agent prompt test](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md):
  progressed to a second item but stopped on an agent-session restriction.
- [Workflow timeout status](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md#2761-container-timeout-cleanup):
  Podman reported an ambiguous client/container exit after the timeout probe.
- [Rust harness execution](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md#27471-rust-harness-candidate-path):
  Cargo rebuilds a substituted candidate; the proof uses the built harness directly.
- [Synthetic candidate boundary](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md#27472-separate-synthetic-candidate):
  the test-only bridge cannot safely run arbitrary candidates.
- [Bounded output](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md#27473-bounded-process-output):
  direct-child output collection is not a general process-tree or container cleanup.
- [Bounded synthetic bridge](specifications/02-test-harness-and-platform-foundation/07-workflow-test-findings.md#27474-bounded-synthetic-bridge):
  resource isolation and authenticated full-suite results remain unproven.
- [DIR recursive listing test](specifications/08-command-catalogue-and-utilities/help/dir-test-findings.md):
  isolated invocation suite has one failing host-path assertion.
