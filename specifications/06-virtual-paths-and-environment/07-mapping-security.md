# Mapping security and identity

**Result:** Each daemon authenticates same-user callers and owns a per-user
mapping registry. System defaults are overlaid by user configuration; runtime
changes are shared only within that user's daemon. Resolve filesystem
operations under the caller's identity; a mapping is not a sandbox or access
grant. Account for symlinks, mapping races and endpoint ownership.

**Acceptance:** A two-user test proves separate daemons and mapping views,
denial of cross-user connections and denial of filesystem access not granted
by the OS. No race or stale endpoint grants another user's privileges.
