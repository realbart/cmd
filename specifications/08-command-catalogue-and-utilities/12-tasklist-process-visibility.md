# TASKLIST and host process visibility

**Result:** When the later Windows command set is implemented, make `TASKLIST`
report the host processes visible to the invoking user's OS identity, not only
processes launched under `batd`. Prefer results comparable to a normal `ps`
listing on Unix. This is separate from BAT daemon isolation: a user must not
be able to connect to another user's daemon even if its process appears in
the OS process list.

Use native OS process enumeration or another documented non-privileged
source. Do not invent missing fields or elevate access; report unsupported
fields, permission limits and OS-specific differences. Research supported
switches, formatting and status against the Windows reference before
claiming compatibility. `TASKLIST` is a later addition, not part of the
initial MS-DOS 6.22 command subset.

**Acceptance:** A controlled process outside BAT and one launched within
BAT are both visible when the OS permits. Where permitted, a process owned
by another user may appear without granting access to that user's daemon or
protected details. Verify filtering, errors, incomplete process metadata,
process exits during enumeration and deadlines; never depend on a fixed
machine-wide process count.

Reference: [Microsoft TASKLIST](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tasklist).
