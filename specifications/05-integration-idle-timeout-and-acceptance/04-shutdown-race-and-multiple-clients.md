# Shutdown race and multiple clients

**Result:** Handle concurrent clients and connections racing either the
idle deadline or an explicit `bat --shutdown`. Serialize the decision to
accept a client with the transition into shutdown. Once shutdown starts,
do not accept a session that cannot be serviced.

**Acceptance:** Closing one of several clients does not start the timer; a
connection during idle shutdown either obtains a usable daemon or receives a
bounded explicit error and can start or connect to a replacement daemon.
During explicit shutdown, existing responsive clients receive a shutdown
notice and exit; failed notification or cleanup is reported. Concurrent
connections must not silently become orphaned sessions. No shutdown request
may affect another user's daemon. A zero idle-timeout request waits for every
connected client, whereas explicit `bat --shutdown` terminates them.
