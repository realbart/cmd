# Launch the interpreter

**Result:** `bat` is one program with two parts:

| Part | Task |
|---|---|
| launcher | Unix-style options and help; [configuration](../01-contracts-and-platform-scope/05-configuration-file.md) and mounts; [translation](../06-virtual-paths-and-environment/05-environment-import.md) of environment, current directory and `PATH`; terminal setup and restoration; call the interpreter and return its exit status |
| interpreter | parsing, variables, redirection and pipes, batch files, internal commands such as `DIR`, `CD` and `SET`, current directory per drive, `START`; the DOS behavior of both `cmd` and `command` |

The launcher does not start a second process and does not end early: it calls
the interpreter, behind one entry (context in, exit status out), in the same
process. `bat -c "dir"` builds the context and runs that literal command text
in the interpreter, as `cmd /c dir` would. `-k` runs its command text in the
same session, then continues with standard input unless the command ended it.

Building the context includes
[finding the DOS directory](../09-memory-packaging-and-compatibility/07-installation-layout.md#finding-the-dos-directory);
without a valid `cmd.exe` there is no interpreter.

## Version and startup

The version shown by `bat --version` is `a.b.c.d`. The first three parts
are the Cargo package version; `d` is the number of complete hours between
the UTC build epoch in `Cargo.toml` and the actual build time. The initial
epoch is 2026-12-29 00:00 UTC. The value is embedded in the binary, not
recalculated at startup. Cargo may reuse a cached binary without rebuilding it.

The maximum `d` is 65535. If a build would exceed it, Cargo reports an error
and asks for `python3 scripts/rollover-version.py`. That script increments
`c`, sets the epoch to 00:00 UTC on the day it runs, and updates `Cargo.lock`
offline. The next build calculates `d` from the new epoch. The script requires
Python 3.11 or later and Cargo.

On an interactive startup, including `-k`, show `🦇 Bat a.b.c.d` before the
prompt or command. If the locale's encoding is known not to support emoji,
show `(|\^-.-^/|) Bat a.b.c.d` instead. On Linux the launcher queries the
environment locale without changing the process locale and recognizes ASCII,
ISO-8859 and Windows-1250 through 1258; an unknown encoding uses the emoji.
Other platforms have not yet implemented this query. The locale is only a
declaration: actual terminal encoding and font support cannot be inferred
with certainty. Do not print a startup banner for redirected or noninteractive
sessions, or for `-c` and direct programs.

External commands, including `cmd.exe` and `command.com`, are
[modules](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md)
loaded by `bat`.

**Acceptance:** The launcher contains no command behavior; the interpreter can
be tested through its entry with a constructed context.
