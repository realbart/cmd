# Detect and start the daemon

**Result:** Discover the invoking OS user's daemon or start it under that
user's identity and wait boundedly for authenticated readiness. Reject any
endpoint belonging to another user; never fall back to another user's daemon.
Without a usable home directory, start a private daemon instead, as defined by
the [per-user singleton](../03-server-and-sessions/12-per-user-singleton.md).

**Acceptance:** A client connects to an existing daemon or a newly ready one;
failed startup, wrong-user endpoints and readiness timeouts produce visible
errors.
