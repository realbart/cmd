# External command families

**Result:** Implement target external commands as on-disk files backed by
trusted Rust-native modules, with explicit versioned I/O and context
contracts and shared filesystem services; see the
[module contract](11-native-prefixed-modules.md#division-of-work-and-module-contract).
Prioritize file/text tools, mapping and interactive utilities; research
device- or hardware-dependent commands independently.

Before broad external-command implementation, the user will decide whether
these commands should be separate projects. One optional proof of concept may
precede the internal-command milestone; its command is not yet selected. It
must exercise the actual command-file and module contract, not just launch an
unrelated host utility. See [implementation order](README.md#implementation-order).

**Acceptance:** Each implemented external command resolves via its real
file, has documented switches and errors, works with virtual paths and
redirection, and returns the expected status. Removing its command file
prevents ordinary lookup. Missing modules fail explicitly, not as success.

`CSCRIPT` and `WSCRIPT` are host-process commands, not trusted in-process
modules, and are maintained as a separate project/package from `bat` and the
in-process command modules. Select an explicit script-engine executable, launch it as a child
process, pass Windows paths/arguments through the normal native-process
boundary, and preserve stdin/stdout/stderr and exit status. Do not load an
engine DLL or script runtime into `bat`, and do not expose module callbacks to
script hosts. Headed/windowed `WSCRIPT` requires a platform-specific windowing
strategy; if unavailable, reject clearly rather than silently substituting
`CSCRIPT`.
