# Rust architecture

The implementation is **Rust throughout**, producing platform-specific
native binaries. .NET and JVM designs are historical research, not build
requirements. `bat` is the primary host launcher; inside the product, `cmd`
resolves to the product interpreter rather than the Windows system shell.

## One daemon per user, sessions and identity

There is at most one active shared `batd` per OS user. On Linux, user A's
clients must never connect to user B's daemon: it runs with B's filesystem
privileges. Use the same per-user isolation model on macOS and Windows. The
shared daemon is the only mapping and session authority for its user, across
that user's clients and installations. Concurrent startup is race-safe;
incompatible daemon versions or competing installations report an explicit
conflict rather than creating duplicate authorities.

The exception is an account without a usable home directory: each outermost
invocation then gets a private daemon that ends with it. See the
[per-user singleton](03-server-and-sessions/12-per-user-singleton.md).

A top-level `bat` invocation outside an existing product session connects to
or starts the caller's `batd`, imports the caller's environment and creates
one new session. Each interactive session has its own native session-host
process as previously required. That process owns the terminal attachment;
native foreground programs use PTY/ConPTY and ordinary OS child processes.
Noninteractive calls use byte streams without allocating a terminal.

Invoking product `bat` or `cmd` from inside an existing session reuses that
session and the same user's daemon. It may create a nested interpreter frame
or child scope where required by batch semantics, but not another session.
Running a batch file is not itself a new session. See
[nested sessions](07-command-interpreter-and-batch/08-nested-bat-sessions.md).

Daemon and clients run under the same OS identity, without elevation. Protect
endpoint discovery, directory ownership, locks and IPC permissions and
authenticate peer credentials on connection; do not rely solely on endpoint
names or environment variables. Reject cross-user, forged, stale or
incompatible connections. Product-level isolation does not hide processes
from ordinary OS tools such as `ps`.

## Context and mappings

An optional system-wide configuration provides defaults; a user's
configuration overrides them. At startup each user's daemon creates its own
runtime mapping registry from those settings. Fresh Linux defaults map `/`
to `A:`. Runtime mapping additions or overrides affect all sessions attached
to that user's daemon, never another user's daemon. Unless a future feature
states otherwise they are not persisted across daemon shutdown.

Each session owns its environment, per-drive current directories, batch state,
streams and cancellation. Mapping updates are atomic and each filesystem
operation observes one consistent per-user version. Import the **invoking
client's** current environment and CWD, translate recognized path variables,
and add the installed DOS command directory to the session's virtual `PATH`.
Do not modify the invoking shell's environment or process-global daemon
environment. See
[environment initialization](06-virtual-paths-and-environment/05-environment-import.md).

## External commands and memory

Product-supplied external commands are real files with `.exe` or `.com`
names. They contain platform-specific Rust/native utility modules, loaded on
demand under a versioned host ABI; virtual filesystem, session state and I/O
are shared services, not copied complete implementations per file. On Unix,
installed DOS command files are **not executable**. They are found and
interpreted by the product, not launched by the host shell. When a command
file is mistakenly given to Windows or Wine, provide a clear diagnostic
where execution formats permit it. Test and record any platform rejection
that occurs before product code can run; do not claim a BAT-specific message
in that case. Direct host execution is not the normal product dispatch path.

Evaluate bounded-prefix/native-payload loading, including the OS loader and
secure temporary files, in
[native command files](08-command-catalogue-and-utilities/11-native-prefixed-modules.md).
Only trusted product modules execute in-process. Arbitrary host executables
remain separate OS processes; extensions alone do not establish trust.
Measure whole-process-tree memory. A loaded module is not a sandbox, and
native code cannot be forcibly cancelled safely in a shared host.

## Transport and installation

Local IPC uses authenticated peers, bounded versioned framing, backpressure
and distinct session identity. Native child re-entry into an existing
session must not trust an environment variable or guessed session ID alone.
PTY/ConPTY ownership, signals and reentrant I/O require native platform
tests. Never delete an endpoint solely because one connection fails.

Use the [platform installation layout](09-memory-packaging-and-compatibility/07-installation-layout.md).
Starting a user's daemon and normal use must not require elevation or
confirmation. Installation of shared files and defaults may require
one-time administrative authorization; user-local installation must also
be available.
