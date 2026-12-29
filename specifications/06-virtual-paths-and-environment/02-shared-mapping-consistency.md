# Cross-session mapping consistency

**Result:** `subst` mappings are [shared state](../04-shared-state/01-state-files.md)
of one user. Updates are atomic and ordered; each file-system operation uses one
consistent version.

**Acceptance:** Concurrent sessions of the same user observe committed
updates, never partial tables. A session on a removed or replaced drive receives
a predictable error or new resolution according to the specified contract.
Separate users have isolated state even when sharing system defaults.
