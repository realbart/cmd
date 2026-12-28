# Virtual path resolution

**Result:** Implement a filesystem abstraction with per-session current drive
and current directory per drive. Distinguish `C:\x`, `C:x`, `\x`, relative
paths and `C:` drive switching. Convert both directions with component-aware
longest-root matching and a deterministic tie policy for overlapping roots.
Normalize `.` and `..`; define UNC, device paths, links, case and inaccessible
or unmapped paths explicitly.

**Acceptance:** Round-trip mapped paths where unambiguous; test overlapping
roots, root boundaries (`/foo` versus `/foobar`), drive-relative paths,
quoted names, symlinks, missing drives and cross-drive `CD`. Unmapped or
ambiguous paths never silently become a different directory.
