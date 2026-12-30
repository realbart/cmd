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
