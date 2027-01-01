# Native command files and misuse diagnostics

## Goal

Implement product command files containing native Rust utility modules.
Invocation inside the product loads and instantiates the payload in the
interpreter process. The interpreter provides the common virtual
filesystem and other session services, so utilities do not each contain a
complete implementation. On Unix these `.exe`/`.com` files are installed
without execute permission; normal host-shell execution is not required.

When a command file is mistakenly executed by Windows or Wine instead of
the product, the goal is a clear diagnostic explaining that it is a BAT
command and cannot be run that way. Investigate small protective prefixes
and other appropriate formats for both `.exe` and `.com`; the mechanism
need not start the client and must not be required for product dispatch.
A universal polyglot is not a gate, but a missing requested diagnostic
must remain a visible acceptance gap.

The prefix may differ by operating system and CPU architecture. A 512-byte
prefix is a size target to investigate, not an assumed achievable size on
every platform. The layout must identify its version, target, payload
location and length without assuming a fixed size for every future version.
Only explicitly trusted artifacts are loaded into the interpreter; extension
and filename alone establish neither trust nor format. On Unix a native
command module must not have any execute permission bit set (`0o111`). If it
does, the file is an executable host command and follows native execution
(including a future Windows/Wine integration) rather than the module loader.

## Division of work and module contract

`bat` holds the interpreter, the internal commands such as `DIR`, `CD` and
`SET`, the session state and the general services. An external command has its
own code in its command file and one `execute` entry: context and arguments in,
exit status out. It runs in the calling process. Rust has no stable ABI, so we
design a versioned interface for the entry and the context.

The context gives a module the session state, streams and services of `bat`.
General work lives there, so that no module implements it again: for example
splitting arguments, parsing switches, showing `/?` help, expanding wildcards,
resolving virtual paths and reporting errors. A module only defines which
parameters it has and what they mean.

Argument parsing is an optional host service rather than a copy of the lexer
in every command. A module declares the command flags and their value rules;
the host then offers a versioned argument-set service with original spelling,
positionals, detected `/?`, flag presence and values. Modules that require
command-specific grammar may decline the service and parse their raw
arguments, but must not reimplement the common rules for quoting, option
recognition, repeated flags or unknown-option reporting where the shared
parser can express them. The service remains available for internal commands
later too, so external and internal implementations do not develop separate
parsing conventions.

A command declaration describes the command name, accepted simple flags,
valued options, aliases, help availability and whether an environment preset
such as `DIRCMD` participates. The same declaration format is usable by
built-ins and modules; the loader/export mechanism may differ, but option
meaning and parsing must not.

The first argument-service operation classifies the host-split tokens. A
module supplies its accepted single-letter flags and receives each token as
positional, `/?`, known flag, or unknown flag, retaining the original bytes.
Unknown flags are reported as part of the parsed result; command-specific
grammar decides whether to continue or fail. Raw `argument_count`/`arguments`
remain available for modules with nonstandard grammars.

Filesystem capabilities grow only through the versioned filesystem service on
the context. New commands must not obtain native paths or open host files
directly. If an operation is missing, add the smallest operation and ownership
contract to the service and its ABI version; do not add a command-specific
backdoor to `Session` or expose platform adapters to modules.

Formatting capabilities belong to a separate versioned culture service in the
module context. A module can request short date, short time, integer grouping
or selected number formatting and receives bytes plus the host-selected
encoding. Date/time metadata comes from the session/filesystem service; the
module never reads native locale state directly.

`cmd.exe` and `command.com` are ordinary external commands with little code.
Their `execute` parses their own parameters (such as `/c`, `/k` and `/d`) with
the general parsing services and calls `start_interpreter` on the context.
`bat` then starts **the program that is running now** as a new process:

- never looked up through `PATH`; on Linux use `/proc/self/exe`, which is the
  running image even if its file was moved or replaced, elsewhere
  `std::env::current_exe()`, which gives only a path;
- the DOS context is handed over and not translated again;
- the caller waits and receives the exit status.

A module therefore does not need to know where `bat` is, and copying or
renaming `cmd.exe` works as for any other command. No special recognition of
its name is needed. How the context is handed over is still to be designed.

**Temporary, during development only:** until the loader exists, `bat` handles
`cmd` and `command` itself. The step that delivers the loader removes this; it
is not part of the finished product.

Current prototype status on Unix: recognized command modules are opened with
`dlopen`, their command-specific marker and execute symbol are checked, and the
handle is closed after use. Interface version 1 provides UTF-8/byte arguments
and a HELP-specific host callback. This is sufficient for the selected
external HELP proof. It is not yet the full session/stream ABI and does not
change the temporary handling of `cmd`/`command`.

Interface version 2 adds a host-owned, versioned filesystem service pointer to
`ModuleContext`. All module filesystem interaction goes through this service;
the operation list is attached to the service rather than as unrelated fields
on the session context. Modules check the service's ABI version before using
it. The filesystem service has its own version, independent of the module
context version. Native paths are never exposed across the ABI.

The first operation in that service is directory enumeration. A module passes
a Windows path and receives visible virtual entries through a callback. The
host resolves mounts, exclusions and case-collisions:

- Input path and returned names are byte spans; names visible in the Windows
  view are valid text in the selected module encoding contract.
- Each entry reports a stable kind: regular file, directory, symlink or other.
- Non-zero callback status stops enumeration.
- The host reports path, permission and iteration errors to the session and
  returns a failure status; modules do not reconstruct host diagnostics.
- TREE and later utilities must use this service rather than reading native
  roots or reimplementing virtual-path visibility.

The second operation is regular-file reading. It accepts a Windows path and
delivers borrowed chunks to a module callback. The host resolves the virtual
path, rejects non-regular and symlink targets, and reports path/permission/read
errors through the session. Chunk callbacks are bounded in size and may stop
the read by returning non-zero. Modules must not retain chunk pointers and
must not access host files directly.

Filesystem service version 3 adds directory creation and shared file copy.
Command modules request these operations by Windows paths; the host resolves
mounts and calls the same copy primitive used by internal COPY. The general
module context also supplies stdout writing so a file module can report
progress without native stream access.

This remains intentionally narrower than the full session/stream ABI.

## Loading alternatives to prototype

1. Investigate an existing suitable native loader, or a purpose-built loader,
   that loads the payload from a byte range in memory. A custom native loader
   is possible in principle, but must correctly support the chosen object
   format and architecture, relocations, imports, thread-local storage,
   initialization, exception unwinding, teardown and platform memory and
   code-signing policies as applicable. Reject unsupported features
   explicitly; do not assume copying bytes into executable memory is enough.
   Compare the maintenance and safety cost with the other alternatives.
2. Let the operating system's standard loader load a separate payload file.
   On Linux, evaluate an anonymous `memfd` together with a usable file
   descriptor path and `dlopen`; availability and executable mappings depend
   on the system environment and policies. Do not assume this Linux-specific
   approach works on Windows or macOS.
3. If necessary, write the payload to a securely created temporary file,
   then use the OS loader. A RAM-backed filesystem is optional, not
   required. Test dependencies, platform execution policy, permissions,
   concurrent invocations, file lifetime and cleanup. Do not assume the
   temporary directory is memory-backed or automatically mount a RAM
   drive; document that the payload can reach persistent storage or swap.
   If no suitable temporary location is available, report the failure.

Choose a reliable approach for each OS and measure correctness, disk and
memory usage and cold/warm latency. A bespoke loader or RAM-backed storage
is optional, not a prerequisite. Cache an already
loaded trusted module where useful, but resolve the actual command file on
each invocation and revalidate the cached module against its current
artifact; removing or replacing the command must not silently invoke stale
or unrelated code.

Use a versioned stable host-module ABI with explicit ownership, session
context, I/O, cancellation and status. A loaded module is not a security or
crash-isolation boundary; in-process cancellation is cooperative. Test
hard timeouts inside disposable hosts rather than terminating a user's
session.

On unsupported platforms or versions, report a clear error when the product
itself can inspect the file. Direct execution may be rejected before the
prefix can run, especially for `.com` files on some Windows configurations.
Record the actual OS or Wine diagnostic, version, architecture and exit
status. If the requested BAT-specific message cannot be delivered, mark
that combination blocked or unsupported; do not silently count a generic
platform rejection as the requested message.

## Existing BAT prefix: observed prior art

The existing [2,048-byte BAT prefix](../../../../RiderProjects/bat/prefix.bin) demonstrates
several paths in the same bytes:

- It has an `MZ` prefix and a PE32 Windows console image. Static
  disassembly shows a UTF-8 console-code-page request, a console message and
  `ExitProcess(0)`; this Windows path has not been run as part of this
  inspection. Changing the console output code page may affect the
  surrounding console and requires explicit handling in a replacement.
- It contains 16-bit DOS code and a DOS message. The user reports it works
  on older DOS versions; that behavior was not independently tested here.
- In isolated Linux tests, `/bin/sh` and Bash's executable-text fallback
  interpret the first line as a command named `MZt` with `>` redirection to
  a file named `=`. The next line emits ANSI cursor-up and erase-to-end
  sequences before the message, visually overwriting the command error when
  stdout and stderr share a terminal. `exit` then returns status zero.
  Calling `execve` directly produced `ENOEXEC`; this is shell fallback, not
  a native Linux executable.

The shell path creates or truncates `=` in the current directory and could
run an actual `MZt` found through command lookup. The cursor sequences do
not remove redirected stderr. These are observed limitations, not behaviors
to reproduce: test that a replacement has no unintended command lookup or
filesystem side effect and propagates appropriate failure status.

The existing file uses 512-byte PE file alignment; the current `.data` raw
section is all zeroes and import data is duplicated in padding. This
suggests room to investigate size reductions, but does not prove a 512-byte
replacement works on Windows, DOS and Unix shells.

## Acceptance

- On each available target, create `.exe` and `.com` command files with
  native payloads. Verify invocation by the product, exact arguments, byte
  streams, errors and exit status. On Unix verify execute bits are absent
  and direct OS execution is refused; measure file sizes.
- The shipped HELP.EXE proof module must resolve through bare `HELP` and
  explicit `.EXE` invocation. Product dispatch must reject a same-looking
  marker outside the discovered DOS command directory.
- Exercise the chosen loader with relocations, imports, initialization,
  teardown and other features the module contract actually permits. Test
  compatible and incompatible targets, malformed and truncated artifacts,
  missing dependencies and unsupported object features.
- Demonstrate repeated and concurrent calls, isolated session contexts,
  clean load failure, optional unload, replacement and deletion behavior.
  Verify temporary storage behavior, secure creation, crash recovery, OS
  policies and bounded cleanup. Verify memory backing only where claimed.
  Record unavailable
  platforms as unverified, not passed.
- Test mistaken direct invocation of `.exe` and `.com` files under real
  Windows and Wine, recording which component produced each diagnostic.
  Verify a clear BAT-specific explanation or explicitly report the
  unfulfilled platform-specific requirement. Run in an isolated directory
  with separate and combined stdout/stderr; no unrelated command may run
  and no unrelated file may be altered. Document why the selected loader is
  reliable on each supported OS and architecture.

References: [Linux `dlopen`](https://man7.org/linux/man-pages/man3/dlopen.3.html),
[Linux `memfd_create`](https://man7.org/linux/man-pages/man2/memfd_create.2.html),
and [Windows `LoadLibraryW`](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryw).
