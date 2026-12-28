# Historical research: native code, CIL or JVM bytecode

**Superseded:** The user has selected Rust-native implementation. This
document records the earlier comparison proposal only; building three
prototypes or revisiting the language choice is not an acceptance gate.

## Decision to make

The earlier discussion considered .NET/CIL, native Rust and JVM-based
implementations. The goal was a cross-platform
batch interpreter, with real product-supplied
external command files named `.exe` or `.com`, shared functionality rather
than a separate virtual filesystem implementation in every file, and
minimal overall resource usage. The following comparison was proposed
before the Rust decision; its requirements are not active.

The three candidates:

1. **CIL and a shared .NET host:** cross-platform managed utility assemblies
   call a versioned shared execution context in a running execution host.
   The runtime is supplied once per installation or shared with other apps.
   Portable CIL is conditional on compatible runtime versions, dependencies
   and platform APIs; the host and any native launchers remain
   platform-specific. See [the managed candidate](../08-command-catalogue-and-utilities/10-managed-command-files.md).
2. **Native machine code and a Rust host:** compile the host and utility
   modules separately for each supported OS and CPU. A native module uses a
   versioned host interface for filesystem, session, I/O and cancellation
   services; the host is responsible for common code. Dynamically loading a
   native module is an option, but `.exe`/`.com` suffixes do not prove that
   the OS can execute or load it. Prove the actual file format and behavior
   separately for every platform. Rust's internal ABI is not a stable plugin
   contract; use a deliberately versioned FFI boundary with explicit
   ownership and error rules if native dynamic modules are selected. Compare
   the [prefixed native module loading alternatives](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md).
3. **JVM bytecode and a shared JVM host:** compile the interpreter and
   utilities to JVM bytecode. The daemon loads and instantiates each trusted
   command through a versioned shared Java interface for filesystem,
   session, I/O and cancellation services; no separate JVM is started per
   utility invocation. A JAR is a candidate command artifact even if it is
   named `.exe` or `.com`: test loading that exact file, dependency
   resolution and identity on all targets. The extension does not make the
   JAR directly executable by the OS. Bytecode portability requires a
   compatible JVM, bytecode version, libraries and platform APIs; the JVM
   itself and native launchers are platform-specific.

   Use a dedicated class loader when unloadability is needed and share
   contract types from a parent loader. Closing a loader releases resources,
   but does not itself force class unloading or memory reclamation; test
   lifecycle and retained references. Treat extensions as trusted code, not
   sandboxed code, and do not use process-global `System.in/out/err` or
   process termination for session-local operations.

No approach guarantees small individual files: static linkage,
dependencies, native launchers and metadata can duplicate code. None
guarantees immediate memory reclamation on unload. All must avoid loading
untrusted extensions into a shared privileged process. Cancellation of
in-process commands is cooperative; the test harness must use disposable
hosts for hard timeouts.

A multicall native executable with links or tiny per-command wrappers is a
useful extra comparison for size. It changes independently loadable command
files and possibly direct-execution behavior; it is an alternative for
review, not permission to silently discard those requirements.

Other portable intermediate formats, such as WebAssembly, also exist.
They require a compatible runtime and explicit host APIs, so they are not
assumed smaller or a free substitute. They are outside the initial three-way
prototype unless separately justified.

## Comparable prototype

Use the same documented, deliberately limited behavior in all candidates:

- A local daemon, a thin client, explicit per-session context and at least
  two small external commands, including one filesystem operation through a
  shared virtual filesystem service and one streaming text operation.
- On-demand invocation of a real `.exe` and `.com` product command artifact,
  concurrent isolated sessions, error status, byte streams and bounded
  cancellation. Test dynamic loading and optional unloading rather than
  presuming either works identically on every OS.
- An experiment for direct host invocation of the very same command file;
  if a launcher, sidecar or alternate format is required, report the changed
  layout explicitly and measure it. Preserve file-based lookup: removing the
  command artifact stops its normal resolution.
- The same workload, inputs, build mode, compatible optimization settings,
  functionality, test timeouts and deployment assumptions. Record any
  functional differences instead of presenting unequal implementations as
  an equal comparison.

Run on Linux, Windows and macOS where provisioned, with the same CPU
architecture when possible. Cross-compilation alone is not an OS test. If a
platform is unavailable, record it as unverified, not passed.

## Measurements and selection

For each target report:

- compressed download size, installed bytes and actual allocated disk
  blocks, counting hard-linked data once; per-command and shared-host sizes;
  runtime and prerequisites both included and separately itemized;
- an otherwise clean installation and installations where a compatible
  .NET runtime or JVM is already present, without pretending that runtime
  disk usage is zero. Compare a standard JVM with a custom `jlink` runtime
  image when viable; test dynamically loaded module dependencies and
  account for runtime updates. Separate multi-platform distribution totals
  from single-machine size;
- cold and warm startup, execution latency and peak, idle and incremental
  process-tree memory for zero, one and several clients and loaded commands.
  Include private and proportional/shared metrics where the OS supports
  them, methods and OS limitations; summed RSS alone double-counts pages;
- separate source/build complexity, compatibility, deployment,
  dynamic-loading and safety risks. Note whether modules are portable
  byte-for-byte and whether native dependencies change that result.

There is no preset size winner or required arbitrary threshold. Store raw
measurements, tool versions, build configuration and reproducible commands.
The decision record must cite the results, any unavailable platform, the
selected format, accepted trade-offs and follow-up work. Compatibility and
correctness take precedence over a small size advantage. If the results do
not justify a clear choice or a user-facing requirement must change, record
the decision as blocked rather than silently relaxing it.

References: [.NET publishing](https://learn.microsoft.com/en-us/dotnet/core/deploying/),
[managed code and IL](https://learn.microsoft.com/en-us/dotnet/standard/managed-code),
[Rust linkage](https://doc.rust-lang.org/reference/linkage.html),
[Java URLClassLoader](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/net/URLClassLoader.html),
[Java class unloading](https://docs.oracle.com/javase/specs/jls/se21/html/jls-12.html#jls-12.7),
[jlink](https://docs.oracle.com/en/java/javase/21/docs/specs/man/jlink.html) and
[WebAssembly portability](https://webassembly.org/docs/portability/).
