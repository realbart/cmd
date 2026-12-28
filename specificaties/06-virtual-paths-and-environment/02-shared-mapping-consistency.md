# Cross-session mapping consistency

**Result:** Each per-user daemon owns its own versioned mapping table.
Updates are atomic, authorized and ordered; each filesystem operation uses a
consistent mapping version. Mappings live for the daemon lifetime unless a
future persistence feature is explicitly specified.

**Acceptance:** Concurrent sessions of the same user observe committed
updates, never partial tables. A session on a removed or replaced drive receives a predictable
error or new resolution according to the specified contract. Separate user
identities have isolated registries even when sharing system defaults.
