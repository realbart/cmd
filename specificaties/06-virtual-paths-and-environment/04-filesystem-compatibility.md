# Filesystem compatibility

**Result:** Implement DOS/Windows filename lookup and file operations on
native filesystems through the abstraction. Specify case-preserving,
case-insensitive lookup, collision behavior, wildcard matching, attributes,
reserved names, long/8.3 names, Unicode and illegal-name representation.
Define which attributes are native, emulated, persisted or unsupported.
Do not assume an unverified private-use character mapping is Windows-compatible.
The agreed Linux hidden-attribute rules are specified separately in
[Linux hidden attributes](08-linux-hidden-attributes.md).

**Acceptance:** Shared filesystem contract tests run on all platforms;
tests cover exact and ambiguous case matches, wildcard corner cases,
permissions, links, metadata and unsupported operations. No collision selects
an arbitrary unintended file.
