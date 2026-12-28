# Idle configuration

# Daemon idle configuration

This applies to the shared daemon; a
[private daemon](../03-server-and-sessions/12-per-user-singleton.md) has no
idle period. The daemon's client-free idle period is configured at daemon startup with
`BAT_IDLE_TIMEOUT_SECS`. The default is **3600 seconds** (one hour). A value
is an ASCII decimal integer from 0 through 604800 seconds (seven days),
inclusive. Zero means stop as soon as the last client leaves, not forcibly
stop connected clients. Empty, signed, fractional, nonnumeric or out-of-range
values are errors: report the invalid setting and do not start the daemon.
There is no implicit infinite or disabled value.

An explicit `bat --idle-timeout SECONDS` changes the running daemon's shared
idle period. On its own, it applies the setting and exits without opening a
session; when combined with a command, as in
`bat --idle-timeout 0 -c 'command'`, it applies the setting and executes
the command. A standalone configuration request must not start a daemon
just to change its timeout: report if none is running and exit nonzero. An
invocation that also starts a session may start the daemon. Validate the
value before making any changes. A control-only request is not counted as
an interactive client session.

The explicit setting affects all clients and remains in effect until changed
again or the daemon restarts. Concurrent updates are serialized; the last
successfully applied update wins. A timeout update and the registration of
its accompanying session must be atomic with respect to idle shutdown, so
zero cannot terminate the daemon before that command starts. Existing clients
remain connected. For an already client-free daemon, an update restarts the
idle period from the successful update; zero initiates shutdown immediately.
Unauthenticated clients cannot change the setting. Merely connecting a client
without this explicit flag does not reconfigure a running daemon. Seconds are
durations measured with a monotonic clock, not a count of user keystrokes.
An authenticated connected client prevents idle shutdown even if the user
does nothing or a long-running command is active. The full period starts
when the final client leaves, or when the daemon starts without any clients.
When a client starts a new zero-timeout daemon, startup may reserve up to
five seconds for its first authenticated connection; otherwise it would
stop before the initiating client could attach. An unused reservation expires.
See [lifecycle](02-prompt-and-process-lifecycle.md) for dead-client cleanup
and [shutdown races](../05-integration-idle-timeout-and-acceptance/04-shutdown-race-and-multiple-clients.md).

**Acceptance:** Test the default and range boundaries, short test values,
invalid inputs, an inactive but responsive client, multiple clients and
reconnection before the deadline. Test a standalone update, a zero-timeout
command with and without other clients, updates racing idle shutdown, and
concurrent updates. The daemon must not silently fall back to the default
on invalid input or forcibly close clients for the soft setting.
