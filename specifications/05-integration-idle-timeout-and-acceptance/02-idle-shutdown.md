# Stop after inactivity

**Result:** Start the configured idle period when the last client leaves
and stop the daemon after the deadline. This timer is independent of
per-client liveness retries; an idle but responsive user is still connected.

**Acceptance:** With a short configured test period, verify the daemon stays
reachable before the deadline, exits afterward within a stated test
tolerance, and does not exit while a responsive client remains connected.
Verify that reconnecting cancels the deadline and that the full period
starts again when the last client leaves.
