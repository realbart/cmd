# External command families

**Result:** Implement target external commands as on-disk files backed by
trusted Rust-native modules, with explicit versioned I/O and context
contracts and shared filesystem services.
Prioritize file/text tools, mapping and interactive utilities; research
device- or hardware-dependent commands independently.

**Acceptance:** Each implemented external command resolves via its real
file, has documented switches and errors, works with virtual paths and
redirection, and returns the expected status. Removing its command file
prevents ordinary lookup. Missing modules fail explicitly, not as success.
