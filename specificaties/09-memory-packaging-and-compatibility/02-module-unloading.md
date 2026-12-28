# Load and unload utility modules

**Result:** Define a versioned contract, Rust-compatible FFI/ABI and trust
policy for native utility modules. Load optional modules on demand, and
release callbacks, threads and references before requesting unload. Specify
and test platform-specific lifetime and ABI rules. A native module is not a
security sandbox.

**Acceptance:** Test successful invocation, missing/incompatible modules,
concurrent sessions and bounded unload verification appropriate to each
supported platform.
Report a module that cannot unload; measure rather than promise immediate
resident-memory reduction. Untrusted or incompatible applications run as
separate processes.
