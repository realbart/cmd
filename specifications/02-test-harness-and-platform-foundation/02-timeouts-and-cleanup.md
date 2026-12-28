# Timeouts and cleanup

**Result:** Bound each test and every blocking start, read, write, connection,
readiness wait and cleanup. Terminate only processes started by the test.

**Acceptance:** Both a deliberately stuck operation and a stuck test end within
their configured limits; a separately bounded cleanup reaps their test-owned
process trees, using platform-appropriate process groups or job objects.
