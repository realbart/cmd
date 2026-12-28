# Major step 2: test harness and platform foundation

Build a reproducible harness for actual processes and PTY/ConPTY adapters.
Every test and potentially blocking operation has a timeout, including cleanup.
See [platform acceptance](../05-integratie-inactiviteit-en-acceptatie/05-platformmatrix-uitvoeren.md)
for native Linux, Windows and macOS execution.

## Testable steps

- [Process and readiness](01-proces-en-gereedheid.md)
- [Timeouts and cleanup](02-timeouts-en-opruiming.md)
- [Failure diagnostics](03-diagnostiek.md)
- [Test isolation](04-testisolatie.md)
- [Terminal test programs](05-terminaltestprogrammas.md)
- [DOS reference testing](06-dos-reference-testing.md)
- [Unattended agent workflow](07-unattended-agent-workflow.md)
