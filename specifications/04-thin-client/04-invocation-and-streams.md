# Invocation and redirected streams

**Result:** Forward host arguments, working directory and environment without
losing argument boundaries. Support `-c`, `-k`, Windows `/c`, `/k`, and
mapping options; define command-string quoting separately from argv quoting.
Do not treat an absolute Unix path as a Windows option.

**Acceptance:** Paths with spaces and metacharacters, empty arguments, stdin,
stdout, stderr and process exit codes survive host invocation. `-k` enters
the prompt after its command; `-c` exits. Non-TTY input and output work
without interactive terminal operations.
