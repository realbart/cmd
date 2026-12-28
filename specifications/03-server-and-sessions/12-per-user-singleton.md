# Per-user daemon singleton

**Result:** Each OS user has exactly one active `batd`, shared only by that
user's clients. Each daemon runs as that user and owns that user's sessions,
mapping registry and lifecycle. System configuration provides defaults and
user configuration may override them; runtime mapping changes are not shared
with other users. No elevated central daemon is required.

Protect local endpoints, authenticate OS peer identity and reject attempts
to connect to another user's daemon, including via substituted socket paths.
Do not try to conceal processes from OS tools such as `ps`.

**Acceptance:** Two simultaneous clients of user A share one daemon and
mapping view. User B gets a separate daemon and registry and cannot connect
to A's endpoint or vice versa, even when endpoint paths are supplied
explicitly. Each daemon has only its owner's OS filesystem permissions.
Verify concurrent startup, idle shutdown/reactivation, stale endpoints,
malicious endpoint substitution, crashes, denied access and incompatible
versions with bounded deadlines. Clients with the same UID and different
login/runtime environment variables must still reuse the same compatible
daemon rather than starting duplicate authorities.
