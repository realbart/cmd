# Virtual path resolution

**Result:** Implement a filesystem abstraction with per-session current drive
and current directory per drive. Distinguish `C:\x`, `C:x`, `\x`, relative
paths and `C:` drive switching. Convert both directions with component-aware
matching: virtual to native uses the deepest mount point; native to virtual
uses the last mount whose native root contains the path.
Normalize `.` and `..`; define UNC, device paths, links, case and inaccessible
or unmapped paths explicitly. Apply
[mount points and exclusions](../01-contracts-and-platform-scope/05-configuration-file.md#mount-points-and-exclusions)
in one place, so every file operation sees the same tree.

**Acceptance:** Round-trip mapped paths where unambiguous; test overlapping
roots, root boundaries (`/foo` versus `/foobar`), drive-relative paths,
quoted names, symlinks, missing drives and cross-drive `CD`. Unmapped or
ambiguous paths never silently become a different directory.
