# Detect and start the daemon

**Result:** Discover the invoking OS user's daemon or start it under that
user's identity and wait boundedly for authenticated readiness. Reject any
endpoint belonging to another user; never fall back to another user's daemon.

**Acceptance:** A client connects to an existing daemon or a newly ready one;
failed startup, wrong-user endpoints and readiness timeouts produce visible
errors.
