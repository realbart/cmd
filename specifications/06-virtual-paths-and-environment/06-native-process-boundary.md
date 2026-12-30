# Native process boundary

**Result:** Resolve the executable and working directory to native paths.
Pass arguments as data without shell injection. Translate arguments only
according to the backslash rule below or when a documented command-specific
contract identifies them as paths. Construct a native child environment
from session state using the [path-value heuristic](05-environment-import.md#path-value-heuristic).
Translate the session `PATH`, including the DOS directory added at explicit
`bat` startup if it remains there. Do not add it again for a native child or
nested `cmd`; respect session edits and deletions. The same session-context
rules apply to all invocation forms. Make the native `bat` launcher discoverable
to a child of a BAT session without changing the parent host shell. This lets
that child re-enter its existing BAT session rather than create another one.

The consistent session-context rule is not implemented for all routes yet.
Currently top-level `PROGRAM [ARGS]...` runs native programs directly with
the startup session environment and unmodified arguments. Executable text
without an interpreter falls back to `/bin/sh`; that shell may change its
environment.
The `-c` and `-k` routes receive the startup session environment but still use
`/bin/sh`, which can alter environment variables itself.

## Native arguments containing paths

The user chose automatic translation for native-command arguments containing an
unescaped backslash. No wrapper or command prefix is needed. This is a product
extension and is **not implemented yet**; it intentionally differs from passing
all arguments unchanged and is not a claim about Windows `cmd.exe`.

Treat the whole argument as a Windows path if it contains an unescaped `\`.
Escape a backslash as `^\` when it is intended literally, including inside
quotes. `^` before a backslash is consumed as the escape, not passed to the
child. The parser now retains command syntax before removing carets, but
native execution does not yet use it to distinguish escapes. Ordinary
command-line quoting and expansion still apply, and an argument with no
unescaped backslash is passed literally after removing these escapes.

```cmd
ls -l "C:\Users\bart"
printf "%s^\n" "a^\b"
```

With `C:\Users` mapped to `/home`, the first invocation supplies `ls` with
`-l` and `/home/bart`. The second passes the literal arguments `%s\n` and
`a\b`. Consequently existing
native commands whose arguments use backslashes as data, such as regular
expressions, must escape them. The heuristic cannot infer intent. A pair of
unescaped backslashes is not an escape: it can start a UNC path, including a
WSL path once supported.

The native program may interpret its arguments again. For example,
`grep ^\^\ bestand.txt` passes two literal backslashes to `grep`; its regular
expression parser then interprets `\\` as one literal backslash to match.
This second interpretation belongs to the native program, not to `bat`; not
every program treats backslashes as escapes.

Resolve path arguments using the session's current drives, directory, mappings,
exclusions and case-collision rules. A destination need not already exist.
An unmapped, ambiguous, inaccessible or unrepresentable path fails the
invocation before any child starts; never silently select a different path.
An argument mixing escaped and unescaped backslashes must fail if the literal
backslash cannot be represented without changing the path.
Do not infer which part of a compound argument is a path. Translate each path
argument independently and retain argument order and boundaries. Arguments
without backslashes are not translated by this rule. Pass arguments directly
as data, not through a native shell.

Acceptance requires bounded native-probe tests for paths and escaped literal
backslashes, multiple arguments, spaces, empty arguments, relative and
drive-relative paths, overlapping mounts, missing output paths, case
collisions, unmapped paths, UNC/WSL when available, quoting and shell
metacharacters. Test escaped and unescaped backslashes inside and outside
quotes, including a program that interprets the resulting backslashes itself.
Confirm invalid paths start no child and arguments without
backslashes remain unchanged.

**Acceptance:** A native probe reports its actual argv, CWD and environment
for spaces, quotes, empty values and unmapped paths. Executing a virtual
executable works; a native program is not assumed to understand `C:\...`
without translation. A child can invoke product `bat` and retain the
session; product-injected non-executable DOS artifacts do not accidentally
shadow native programs. Test user-authored PATH entries separately.
