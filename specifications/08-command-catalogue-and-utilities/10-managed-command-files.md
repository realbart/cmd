# Managed external command files

**Historical research only:** Rust-native modules are now selected. This
former .NET/CIL candidate is retained as prior art and is not an active
requirement, task or acceptance gate. See
[native command modules](11-native-prefixed-modules.md).

## Requirement and scope

Product-supplied external commands have actual on-disk files named with
`.exe` or `.com` extensions, while their implementation is a managed .NET
assembly. When invoked from the product prompt, the daemon's managed
execution host loads the corresponding trusted assembly on demand and creates a command
invocation in the existing runtime. In this candidate it must not start another .NET runtime
for every trusted utility invocation.

The preferred direct-host experience is that the command file starts the
product client itself via a small header or equivalent. Whether the exact
same file can be both a directly loadable .NET assembly and a native
executable on each platform is an **experimental question**, not an assumed
property. Direct invocation must not accidentally call the operating system's
unrelated `cmd.exe`.

The top-level product name may become `bat`; this is not yet a decision.
Until naming is settled, `cmd` retains its existing specified interface,
including resolving to the product interpreter inside its own prompt.

## Proposed dispatch

1. Apply the selected profile's built-in precedence, current-directory and
   PATH search rules to find a real command file. Removing the file prevents
   normal resolution; an unrelated file with the same basename is not enough.
2. Verify that the resolved artifact is an explicitly trusted product module;
   the verification must apply to the bytes actually loaded, including when
   a file is replaced or a cached module exists.
   Load that artifact as a managed assembly, despite its `.exe` or `.com`
   name, using an appropriate load context. Validate actual format and
   contract version; the extension alone does not establish type or trust.
3. Instantiate an invocation, passing an explicit context containing
   virtual filesystem, session environment and current directories, input,
   output, error stream and cancellation. Invoke it with the original
   argument vector and return its status and errors to the interpreter.
   Shared assembly code may be cached, but invocation state is not shared
   across sessions.
4. An arbitrary native executable or an untrusted managed executable is
   not loaded into the daemon merely because it has an executable extension.
   Launch it as an external process under the caller's OS identity, subject
   to the separate native-execution and authorization contracts.

This adapts the earlier
[BAT plan](../../../../RiderProjects/bat/IMPLEMENTATION_PLAN.md), which proposed loading
utilities such as `SUBST` and `XCOPY` as libraries and calling an alternate
`Main(IContext, params string[])`. A versioned contract and instance
lifetime must be specified and tested; the precise interface is not yet
frozen. Shared contract types are loaded once in the appropriate parent
context; avoid process-global `Console`, environment and CWD changes.

## Direct-host execution: prototype alternatives

- **Preferred experiment: one managed command file with a tiny launch
  header.** Demonstrate that the OS starts the file and that the daemon can
  still load the intended assembly from it. On Unix, a normal shebang must
  appear at the beginning of a script; a directly loaded managed PE assembly
  has its own format requirements. Windows uses different executable
  loading rules. Do not promise that merely prepending a script to a DLL
  yields a valid directly loadable assembly on all platforms.
- **Envelope experiment:** Put a host-launchable header and a bounded
  managed payload in the same file; the daemon identifies and loads the
  payload, for example from a stream. The complete file is then an envelope,
  not necessarily itself a directly loadable assembly. Prove payload
  boundaries, dependency loading, diagnostics, deployment and performance.
  Windows and Unix may require different envelope formats.
- **Fallback:** Keep the `.exe`/`.com` managed module as the actual product
  command file and provide a separate lightweight host launcher or wrapper
  that forwards the exact file identity to the daemon. This changes the
  direct-host artifact layout and must be documented rather than presented
  as the desired single-file result. A common launcher with links or small
  platform-specific wrappers is preferable to copying a large native prefix
  into each utility unless measurements show otherwise.

For each approach, distinguish execution from Unix shells, direct OS process
launch and Windows shells; a `.com` suffix or executable bit alone does not
prove that a host will launch the file correctly. Forward arguments as a
structured vector, preserve streams, cancellation and exit status, and use
the resolved file identity rather than recursively resolving its basename.
Determine how the launcher finds the installed product after relocation.

## Memory, isolation and failure

The runtime and shared interpreter remain loaded while the execution host is
alive. Modules can be loaded once and reused; consider a collectible
`AssemblyLoadContext` for infrequently used modules only after measuring
startup and memory. Unload is cooperative and is neither immediate nor a
security sandbox. Native AOT is not assumed to provide this loading model.

Only trusted modules run in-process. They cannot acquire other users' OS
rights through a system-wide daemon: use the per-identity host and
authorization decision gates described in the
[architecture](../04-architecture.md). A shared host also means one module
can crash or corrupt other sessions; use process isolation where the trust or
fault-containment contract requires it.

In-process cancellation is cooperative: a timeout cannot safely guarantee
that an arbitrary managed call stops. Timeout tests must run against a
disposable test execution host that the harness can terminate, with bounded
cleanup; they must never kill a shared production host or other users'
sessions. Report failed loads, incompatible contracts, unexpected exceptions,
and blocked or unsuccessful unloads explicitly.

## Acceptance

- On Linux, Windows and macOS, demonstrate a trusted managed module actually
  loaded from a resolved `.exe` and `.com` path, invocation through the
  shared runtime, and no new .NET runtime per invocation. Verify exact
  artifact identity, missing/deleted files, wrong format, untrusted modules,
  contract mismatch and dependencies.
- Execute concurrent sessions with distinct CWDs, environments, streams and
  arguments; verify status, binary redirection, cancellation and no
  cross-session leaks. Test paths with spaces, quotes and empty arguments.
- Prototype host execution on each OS, including both suffixes, installation,
  relocation and absent daemon. Record whether the single-file header works;
  if not, report the measured limitation and the required fallback.
- Test repeated calls and optional unload with bounded deadlines in a
  disposable host. Measure process-tree startup time, executable sizes,
  shared runtime memory and module memory before and after unload; do not
  equate a successful unload request with an immediate RSS reduction.

References: [.NET assembly loading](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.loader.assemblyloadcontext.loadfromassemblypath),
[assembly unloadability](https://learn.microsoft.com/en-us/dotnet/standard/assembly/unloadability),
and [host-invocable files](06-host-invocable-files.md).
