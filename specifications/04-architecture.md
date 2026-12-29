# Rust architecture

The implementation is **Rust throughout**, producing platform-specific
native binaries. .NET and JVM designs are historical research, not build
requirements. `bat` is the primary host launcher; inside the product, `cmd`
resolves to the product interpreter rather than the Windows system shell.
The previous design with a daemon is described in [history](00-history.md).

## One program, no daemon

There is no daemon, no session host and no local protocol. The only installed
files are `bat` and command files that DOS also has. Libraries and crates are
linked in and add no files. The `libc` crate is approved; any other dependency
needs a user decision.

```text
terminal -> bat (interpreter) -> programs on the same terminal
                   |
                   +-- shared state files
```

Each top-level `bat` is one independent process. It prepares the DOS context
and runs the interpreter; see
[launch the interpreter](03-launcher-and-processes/02-launch-interpreter.md).
Programs inherit its terminal or streams; see
[processes and streams](03-launcher-and-processes/03-processes-and-streams.md).

The operating system loads the code of a binary or module once and shares it
between processes, so only the data of a session costs memory per process.
This holds only while all processes load the same file, not private copies.

## Nested interpreters

A nested `cmd` is a new process, as on Windows: the `cmd.exe` module asks the
running program to start itself
([module contract](08-command-catalogue-and-utilities/11-native-prefixed-modules.md#division-of-work-and-module-contract)).
It gets a copy of the
environment and the current directories, its changes do not return, and `exit`
closes only itself. Running or calling a batch file starts no process.

## Context and mappings

An optional system-wide configuration provides defaults; a user's
configuration overrides them. Fresh Linux defaults map `/` to `A:`. Each
process builds its mounts at start. `subst` mappings and file attributes are
[shared state](04-shared-state/README.md) of one user, never of another.

Each interpreter owns its environment, per-drive current directories and batch
state. Import the **invoking process's** environment and current directory,
translate recognized path variables, and add the installed DOS command
directory to the virtual `PATH`. Do not modify the invoking shell's
environment. See
[environment initialization](06-virtual-paths-and-environment/05-environment-import.md).

## External commands and memory

Product-supplied external commands are real files with `.exe` or `.com`
names. They contain platform-specific Rust/native utility modules, loaded on
demand under a versioned host ABI; virtual file system, session state and I/O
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
native code cannot be forcibly cancelled safely in a shared process.

## Platforms and installation

Operating-system specific code (terminal, process, signal, file locking) lives
behind one platform module, so that another platform means another
implementation. The product runs without elevation.

Use the [platform installation layout](09-memory-packaging-and-compatibility/07-installation-layout.md).
Normal use must not require confirmation. Installation of shared files and
defaults may require one-time administrative authorization; user-local
installation must also be available.
