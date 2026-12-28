# Program resolution and execution

**Result:** Specify built-in precedence, current-directory/PATH search,
extension and profile-specific PATHEXT order, `.bat`/`.cmd` dispatch and
native executables. Resolve trusted shipped utilities using their actual
on-disk `.exe` or `.com` native Rust artifact and registration; see
[native modules](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md).
Native external processes receive native CWD and explicit
argument/environment treatment.

**Acceptance:** Tests distinguish a built-in from shadowing files, verify
search order and missing/not-executable errors, run batch and native probes,
and verify that removing a shipped external command's file prevents its
normal file-based resolution.
