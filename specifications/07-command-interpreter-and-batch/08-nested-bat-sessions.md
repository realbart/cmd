# Nested BAT invocation reuses the session

**Result:** An invocation of the product's `bat` or `cmd` inside an existing
product session reuses that session and its daemon, whether that is the shared
or a [private daemon](../03-server-and-sessions/12-per-user-singleton.md). A nested
interpreter may have a separate logical frame, environment scope and exit
status where DOS/CMD compatibility requires them, but it does not allocate
another session. Executing, chaining or calling a `.bat`/`.cmd` file likewise
does not create a new product session merely because it is a batch file.

Implement both prompt/batch dispatch and a `bat` launcher invoked from a
native child running inside the session. Re-entry must use an authenticated,
scoped channel bound to the session and OS identity, not merely trust an
environment variable or guessable identifier. Route nested stdin/stdout/stderr,
terminal ownership, cancellation and exit status without deadlock; returning
from the inner invocation must not close the parent session. An unrelated
top-level `bat` invocation creates a distinct session even if `batd` is
already running.

**Acceptance:** Record daemon identity, session IDs, session-host PIDs and
session counts. Test nested `bat -c`, `bat -k`, nested `cmd`, batch `CALL`
and a native child invoking `bat`, with redirected and interactive streams.
All retain the outer session identity and leave it usable afterward; a
separate top-level client creates a second session but shares the same
daemon. Verify environment/CWD scoping and status against the relevant
compatibility profile. Test unauthenticated or stale re-entry, cancellation,
disconnect and two concurrent clients with timeouts.
