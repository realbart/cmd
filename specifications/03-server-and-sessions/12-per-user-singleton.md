# Per-user daemon singleton

**Result:** Each OS user has at most one active *shared* `batd`, used only by
that user's clients. An account without a usable home directory, such as many
system accounts, instead gets a *private* daemon per outermost invocation.
Every daemon runs as its user and owns its sessions, mapping registry and
lifecycle. System configuration provides defaults and user configuration may
override them; runtime mapping changes are not shared with other users. No
elevated central daemon is required.

## Shared or private daemon

On Linux and macOS the home directory comes from the OS account database, not
from `HOME`. It is usable when it exists, is a directory owned by the user and
writable, and can hold the rendezvous described in the
[installation layout](../09-memory-packaging-and-compatibility/07-installation-layout.md),
including a socket path within the platform limit and working sockets and
locks. A usable home means the shared daemon; otherwise `bat` starts a private
daemon. Windows uses a per-SID named pipe and does not depend on the home
directory.

Fall back to a private daemon only because the home is not usable. An unsafe
existing rendezvous (foreign owner, symlink or permissions open to others), a
failed or timed-out shared daemon startup and a version conflict are visible
errors, so that a user's sessions are never silently split.

## Private daemon

- The outermost `bat` starts it as its child and connects over a channel that
  only the two inherit. It publishes no discoverable endpoint.
- It serves that invocation and everything nested inside it, so a nested `bat`
  sees the same mappings, `subst` results and attribute state as its parent.
  Nested access is authenticated as described for
  [nested sessions](../07-command-interpreter-and-batch/08-nested-bat-sessions.md).
  If it needs a socket, that socket lives in a new, randomly named directory
  with mode `0700`, which is removed when the daemon exits.
- It exits, with bounded cleanup, as soon as the outermost invocation ends or
  its `bat` disappears. No idle period applies.
- It shares nothing with other invocations, including those of the same
  account.
- `bat --idle-timeout SECONDS` on its own reports that there is no shared
  daemon and exits nonzero. With a command the value is validated but has no
  effect. `bat --shutdown` reports that no daemon is running and succeeds.

Protect local endpoints, authenticate OS peer identity and reject attempts
to connect to another user's daemon, including via substituted socket paths.
Do not try to conceal processes from OS tools such as `ps`.

**Acceptance:** Two simultaneous clients of user A share one daemon and
mapping view. User B gets a separate daemon and registry and cannot connect
to A's endpoint or vice versa, even when endpoint paths are supplied
explicitly. Each daemon has only its owner's OS filesystem permissions.
Verify concurrent startup, idle shutdown/reactivation, stale endpoints,
malicious endpoint substitution, crashes, denied access and incompatible
versions with bounded deadlines. Clients with the same UID and a usable home
but different `HOME`, `XDG_RUNTIME_DIR` or `TMPDIR` values must still reuse
the same compatible daemon rather than starting duplicate authorities.

For an account without a usable home, verify that a batch file runs, that a
nested invocation reaches the same private daemon, that two concurrent
invocations get separate daemons, and that no daemon, socket or directory
remains after normal exit or after the client is killed. An unsafe rendezvous
in a usable home must produce an error rather than a private daemon.
