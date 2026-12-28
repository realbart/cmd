# Run the platform matrix

**Result:** Run harness, daemon, client and end-to-end tests natively on the
agreed Linux, Windows and macOS targets. Use a native Windows CI runner first;
a Windows VM is optional for interactive desktop or specific configurations.
WSL tests Linux and does not replace native Windows testing.

**Acceptance:** Publish results by OS and architecture, including justified
skips. Windows tests cover actual ConPTY; interactive keyboard/mouse checks
are recorded separately where CI has no desktop.
