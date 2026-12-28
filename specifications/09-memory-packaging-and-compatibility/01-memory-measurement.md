# Measure memory and startup

**Result:** Establish reproducible cold/warm measurements for one idle daemon,
one and multiple clients, active PTY hosts, nested `cmd` and representative
utilities. Report process counts, private committed/private dirty memory and
shared/proportional measures where the OS exposes them, plus resident memory,
startup latency, OS, build, architecture and sampling method.

**Acceptance:** Measure the selected Rust design with identical workloads;
set numerical budgets only after baseline measurement. Show incremental
cost of each extra session and utility, distinguish shared pages from private
process memory, and measure installed binary and temporary payload sizes.
A .NET/JVM comparison is not required.
