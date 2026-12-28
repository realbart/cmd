# Protocol and framing

**Result:** Implement the versioned framing and limits of the local contract.

**Acceptance:** Fragmented and coalesced frames are reconstructed correctly;
invalid or incomplete frames cause the specified error without unlimited
waiting or memory use.

## Current Unix idle-timeout control

The authenticated client may send `SET_IDLE_TIMEOUT CONTROL SECONDS` as its
first control frame for a standalone update, or
`SET_IDLE_TIMEOUT SESSION SECONDS` when a session follows. A successful update
receives `IDLE_TIMEOUT_OK`; a session request then sends the normal invocation.
The daemon reserves an accepted connection while identifying it, but a
control-only request is not counted as a session and its completion does not
restart the idle deadline.
