# Major step 2: test harness and platform foundation

Build a reproducible harness for actual processes and PTY/ConPTY adapters.
Every test and potentially blocking operation has a timeout, including cleanup.
See [platform acceptance](../05-acceptance/05-run-platform-matrix.md)
for native Linux, Windows and macOS execution.

## Testable steps

- [Process and readiness](01-process-and-readiness.md)
- [Timeouts and cleanup](02-timeouts-and-cleanup.md)
- [Failure diagnostics](03-diagnostics.md)
- [Test isolation](04-test-isolation.md)
- [Terminal test programs](05-terminal-test-programs.md)
- [DOS reference testing](06-dos-reference-testing.md)
- [Unattended agent workflow](07-unattended-agent-workflow.md)

The current ordered tasks for the unattended workflow are in
[its task list](07-unattended-agent-workflow-tasks.md).
