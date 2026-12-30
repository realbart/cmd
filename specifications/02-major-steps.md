# 2. Major steps

Each directory contains a main specification and individual testable steps.
The sequence is a work plan rather than a claim that implementation exists.

1. [Contracts and platform scope](01-contracts-and-platform-scope/README.md)
2. [Test harness and platform foundation](02-test-harness-and-platform-foundation/README.md)
3. [Launcher and processes](03-launcher-and-processes/README.md)
4. [Shared state](04-shared-state/README.md)
5. [Integration and acceptance](05-acceptance/README.md)
6. [Virtual paths and environment](06-virtual-paths-and-environment/README.md)
7. [Command interpreter and batch](07-command-interpreter-and-batch/README.md)
8. [Command catalogue and utilities](08-command-catalogue-and-utilities/README.md)
9. [Memory, packaging and compatibility](09-memory-packaging-and-compatibility/README.md)

These are areas, not a strict dependency graph. Complete the needed foundations
first and prioritize the modern `cmd.exe` startup parameters and corresponding
`bat` options early; optionally prove the external-command mechanism with at most one
utility; then prioritize internal commands. Broader external-command work
waits for the user's later project-organization decision. The exact proof of
concept is undecided. See [command priorities](08-command-catalogue-and-utilities/README.md).

The [history](00-history.md), [architecture](04-architecture.md), [compatibility policy and sources](05-compatibility-and-sources.md)
apply across all steps.
