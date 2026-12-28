# Invocation and redirected streams

**Result:** Forward host arguments, working directory and environment without
losing argument boundaries. `bat` accepts Unix-style options only (`-c`, `-k`,
mapping options), so `/c` or `/?` is a path. Windows `/c` and `/k` belong to the
product's `cmd` launcher and interpreter. Define command-string quoting
separately from argv quoting.

**Acceptance:** Paths with spaces and metacharacters, empty arguments, stdin,
stdout, stderr and process exit codes survive host invocation. `-k` enters
the prompt after its command; `-c` exits. Non-TTY input and output work
without interactive terminal operations.
