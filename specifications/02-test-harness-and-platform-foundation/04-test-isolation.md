# Test isolation

**Result:** Isolate shared state, configuration and temporary files per test;
real users' mappings and attributes must never be modified by tests. Use
disposable OS users, containers or VMs for real cross-user tests; use explicit
test-only isolated contexts for other tests.

**Acceptance:** Parallel tests do not interfere or touch a real user's state.
Cross-user tests exercise genuine OS identities rather than only mocks. No
test-owned processes or test files remain after success, failure or timeout.
