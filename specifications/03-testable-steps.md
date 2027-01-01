# 3. Small, testable steps

Each [feature area](02-major-steps.md) has its own directory, a `README.md`
and subfeature specifications. As work becomes relevant, translate it into
small, ordered, numbered tasks in the responsible feature. Each task records
its status, acceptance evidence, blockers and next action there; do not infer
completion from acceptance criteria.

Use hierarchical numbers: `1` for a feature, `1.1` for its subfeature,
`1.1.1` for a task and `1.1.1.1` for a further subtask when needed. The
numbers describe the hierarchy; existing directory and file names can retain
their leading zeroes. For example, feature `2.7` is stored under directory
`02-test-harness-and-platform-foundation` in `07-unattended-agent-workflow.md`.

When a task requires another feature, add the necessary prerequisite
subtasks under that feature, link both ways, and complete them first. Keep
deferred detail in a separate file linked from the relevant feature and read
it only when that work is reached. The root [PROGRESS.md](../PROGRESS.md)
is only a bookmark for the current task and its active attempts or blockers.

Record test findings separately in a feature-local file, with the observed
result, expected behavior, evidence, status and next action. Link open
findings from [TEST-FINDINGS.md](../TEST-FINDINGS.md) for easy triage; remove
resolved entries from that short index while retaining their feature evidence.
Findings do not bypass task prerequisites or protected test gates.

The earlier progress history is preserved in
[the deferred archive](deferred/progress-before-feature-handoff.md).
It has not been exhaustively reconciled with the feature specifications.
When an older feature is reached, search the relevant archive entries and
check the actual files and tests before recording its status. Never treat an
unreviewed or historical status as proof that the feature is complete.
