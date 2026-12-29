# Filesystem compatibility

**Result:** Implement DOS/Windows filename lookup and file operations on
native filesystems through the abstraction. Specify case-preserving,
case-insensitive lookup, collision behavior, wildcard matching, attributes,
reserved names, long/8.3 names, Unicode and illegal-name representation.
Define which attributes are native, emulated, persisted or unsupported.
Do not assume an unverified private-use character mapping is Windows-compatible.
The agreed Linux hidden-attribute rules are specified separately in
[Linux hidden attributes](08-linux-hidden-attributes.md).

## Names that differ only in case

Decided by the user. Paths resolve without regard to case, and names keep the
case they have, also on a filesystem that is case-sensitive; `bat` simulates
this. The rule applies to every component of a path:

1. A name written exactly as given wins.
2. Otherwise the only name that matches without regard to case is used.
3. If several names match and none exactly, the command fails with an error;
   `bat` never picks one.

With `Report.txt` and `report.txt` side by side, `report.txt` opens the second
and `REPORT.TXT` is an error. With only `Report.txt`, every casing opens it.
If a directory cannot be scanned reliably, a non-exact lookup fails instead
of assuming that no matching name exists; an exact name can still be used.
`CD` and the prompt show the names as they are on disk, as Wine does; whether
Windows instead keeps the casing as typed is still to be verified
(`tests/reference/directories.bat`).

**Acceptance:** Shared filesystem contract tests run on all platforms;
tests cover exact and ambiguous case matches, wildcard corner cases,
permissions, links, metadata and unsupported operations. No collision selects
an arbitrary unintended file.
