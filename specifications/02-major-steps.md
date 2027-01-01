# 2. Major steps

Each numbered directory is a feature area with a main specification and
subfeatures. Its number identifies the feature, not a claim that it is done.
Translate work into ordered tasks in the feature as it becomes relevant; the
current task is the short bookmark in [PROGRESS.md](../PROGRESS.md).

1. [Contracts and platform scope](01-contracts-and-platform-scope/README.md)
2. [Test harness and platform foundation](02-test-harness-and-platform-foundation/README.md)
3. [Launcher and processes](03-launcher-and-processes/README.md)
4. [Shared state](04-shared-state/README.md)
5. [Integration and acceptance](05-acceptance/README.md)
6. [Virtual paths and environment](06-virtual-paths-and-environment/README.md)
7. [Command interpreter and batch](07-command-interpreter-and-batch/README.md)
8. [Command catalogue and utilities](08-command-catalogue-and-utilities/README.md)
9. [Memory, packaging and compatibility](09-memory-packaging-and-compatibility/README.md)

Express cross-feature prerequisites as numbered tasks under the feature that
must be completed first, linking back to the dependent feature. Preserve the
existing startup-parameter and command priorities when placing those tasks;
do not infer readiness merely from a directory number. See
[task organization](03-testable-steps.md) and
[command priorities](08-command-catalogue-and-utilities/README.md).

The [history](00-history.md), [architecture](04-architecture.md), [compatibility policy and sources](05-compatibility-and-sources.md)
apply across all steps.
