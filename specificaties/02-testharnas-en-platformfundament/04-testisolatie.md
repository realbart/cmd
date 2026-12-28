# Test isolation

**Result:** Isolate endpoint, mapping authority, configuration and temporary
files per test; real users' daemon mappings must never be modified by tests.
Use disposable OS users, containers or VMs for real singleton and cross-user
tests; use explicit test-only simulated or isolated contexts for other tests.
A test namespace must not let production clients bypass per-user singleton
or peer authentication.

**Acceptance:** Parallel tests do not interfere or attach to a real user's
daemon. Singleton and cross-user tests exercise genuine OS identities and
authentication rather than only mocks. No test-owned processes or test files
remain after success, failure or timeout.
