# Package launchers and runtime

**Result:** Package a thin client, per-session host, daemon, interpreter,
trusted Rust-native modules and actual external command files for each OS
and architecture. Load `.exe`/`.com` modules dynamically without marking
Unix DOS command files executable. Follow the
[installation layout](07-installation-layout.md) and test the selected
[native loader](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md).

**Acceptance:** A clean machine with only the documented prerequisites can
install, relocate and run interactive and batch examples. Verify client and
command file sizes, dependency resolution, OS execution rules, permissions,
per-user daemon startup and noninteractive installation. A protective prefix
is optional and no managed runtime is required.
