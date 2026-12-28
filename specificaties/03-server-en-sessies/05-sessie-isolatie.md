# Session isolation

**Result:** Support multiple concurrent sessions with independent mutable
session state and shared mapping authority.

**Acceptance:** Two sessions have distinct hosts; unique input, output,
environment changes and working directories do not leak between them.
