# Reconnect before deadline

**Result:** Cancel the idle timer when a new client is accepted.

**Acceptance:** The daemon stays active while a client is connected and starts
a full new idle period after that last client leaves.
