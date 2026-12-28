# Concurrent client startups

**Result:** Coordinate concurrent starts without deleting a live endpoint or
trusting a reused PID.

**Acceptance:** Concurrent clients connect to one authorized registry
authority without hanging or conflicting; crash recovery is bounded.
