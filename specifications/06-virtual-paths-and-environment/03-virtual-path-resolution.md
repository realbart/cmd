# Virtual path resolution

**Result:** Implement a filesystem abstraction with per-session current drive
and current directory per drive. Distinguish `C:\x`, `C:x`, `\x`, relative
paths and `C:` drive switching. Convert both directions with component-aware
matching: virtual to native uses the deepest mount point; native to virtual
uses the last mount whose native root contains the path.
Normalize `.` and `..`; define UNC, device paths, links and inaccessible
or unmapped paths explicitly. Look names up as described under
[names that differ only in case](04-filesystem-compatibility.md#names-that-differ-only-in-case). Apply
[mount points and exclusions](../01-contracts-and-platform-scope/05-configuration-file.md#mount-points-and-exclusions)
in one place, so every file operation sees the same tree.

When a configured native mount root contains `..`, resolve it at session
initialization using the filesystem, following symlinks before their parent
components. Store the resulting directory for both translations. Other mount
roots retain their supplied spelling and existing symlink behavior.

**Acceptance:** Round-trip mapped paths where unambiguous; test overlapping
roots, root boundaries (`/foo` versus `/foobar`), drive-relative paths,
quoted names, symlinks, missing drives and cross-drive `CD`. Unmapped or
ambiguous paths never silently become a different directory.
