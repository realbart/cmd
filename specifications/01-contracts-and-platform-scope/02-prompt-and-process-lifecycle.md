# Prompt and process lifecycle

# Client sessions and daemon lifecycle

Each connected client owns a separate native session host and its foreground
work. The daemon owns the shared interpreter and per-user shared state. A
normal shell exit ends that session and its client; it does not stop other
clients or immediately stop the daemon. A disconnected session is not
reattached: a later connection starts a new session.

## Client liveness is not daemon idleness

A quiet user or a long-running program is not an unresponsive client.
Client and daemon must exchange liveness messages independently of user
input and output. Starting after session registration, the daemon sends a
probe and waits up to five seconds for its reply; it sends the next probe
five seconds after the previous one. After three consecutive unanswered
probes, it declares only that client unresponsive, closes its connection
and cleans up its session host and owned foreground work. A valid reply
resets the missed-probe count. An explicit disconnect triggers the same
session cleanup without waiting for probes. Allow at most five seconds for
graceful cleanup, then force termination and allow at most another five
seconds to confirm it. Never target another client's processes by name.
Failure to complete cleanup is reported rather than silently treated as
success.

The daemon remains available while any authenticated client is connected.
Only after the final client leaves does the separate, configurable
[daemon idle period](04-idle-timeout-configuration.md) begin. A new
connection cancels that period; after its last client leaves, a full new
period begins. `bat --idle-timeout 0`, optionally followed by `-c` and a
command, requests a soft stop when the last client leaves; it does not
disconnect other clients. The setting is shared by the daemon as described
in the idle configuration contract.

## Explicit shutdown

`bat --shutdown` explicitly requests shutdown of the current user's daemon;
it must not start a new daemon just to stop it. An authorized request
overrides the idle period and stops accepting new sessions. The daemon
notifies all connected clients before closing their connections, then
cleans up their session hosts and owned work with bounded escalation.
Responsive clients display a shutdown message, restore their local terminal
and exit nonzero. A client disconnected before it receives the notification
must instead report the lost connection and exit nonzero; delivery cannot be
guaranteed to an unreachable client. The requesting invocation reports the
outcome; if no daemon is running it reports that fact and succeeds.
Unauthorized requests must not stop another user's daemon. See
[shutdown races](../05-integration-idle-timeout-and-acceptance/04-shutdown-race-and-multiple-clients.md).

**Acceptance:** Exercise normal session exit, a quiet responsive client, a
nonresponsive client with another client still working, explicit disconnect,
and forced shutdown with multiple clients. Verify messages, exit statuses,
terminal restoration, bounded cleanup and cross-user isolation.
