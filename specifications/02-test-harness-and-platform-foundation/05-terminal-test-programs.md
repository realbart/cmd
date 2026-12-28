# Terminal test programs

**Result:** Provide helpers that read terminal input, emit output, change
terminal modes and toggle mouse reporting in a controlled way.

**Acceptance:** The harness detects each state change without arbitrary sleeps,
including on Windows with a real ConPTY.
