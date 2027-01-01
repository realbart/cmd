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

## Linux links in the Windows view

The user chose a Windows-compatible view of Linux links, with persistent
product metadata where Linux alone cannot preserve the distinction. This is
a specification, not a claim that the link operations are implemented.
The filesystem abstraction supplies the same classification to all product
commands; individual commands still require the documented command and flag
research before implementation.

| Linux entry | Windows-facing meaning |
|---|---|
| Symbolic link with verified product metadata | The file symbolic link, directory symbolic link or directory junction that the product created. |
| Other symbolic link to an accessible regular file or directory | A file or directory symbolic link, respectively; do not infer a junction. |
| Other symbolic link whose target is missing, inaccessible or not a regular file or directory | A symbolic link of unknown target type; do not invent file/directory or junction metadata. |
| Regular file with multiple hard links | One file with multiple names for the same underlying file, not a symbolic link or reparse point. There is no distinguished original name. |
| Other regular file | A file; it may have hard links outside the visible tree. |

Use link metadata without following the final link when determining whether
the entry is a symbolic link. When inspecting an untracked link's target,
respect the same mappings, exclusions, permissions and case rules as other
product operations. If the target cannot be classified safely, keep its type
unknown. A later target change can change the inferred type of an untracked
Linux symlink; it does not change a verified product-created type.

File and directory symbolic links and junctions are Windows reparse points;
`DIR`'s reparse-point selection includes them. Hard links are not reparse
points. Display each known kind using the selected Windows command profile;
do not fabricate an original hard-link target or a Windows type for an unknown
symlink. Exact formatting and behavior for each command and flag require
reference fixtures, including broken links, before they are implemented.

### Creation and target behavior

- Create file and directory symbolic links as Linux symbolic links. Support
  the Windows target forms required by the selected profile when they can be
  represented faithfully. Preserve relative targets as relative to the link's
  parent; do not follow a symlink and then apply `..` as if it were purely
  lexical. A missing target must not prevent a symbolic link where the
  selected Windows behavior permits it.
- A directory junction is also backed by a Linux symbolic link, but its
  Windows type and relevant target information are persisted separately.
  Enforce the selected Windows profile's junction constraints; in particular,
  do not treat a file or a mapped network target as a junction. Where the
  required behavior cannot be represented, report an error rather than
  silently creating a different kind of link.
- Create hard links as actual Linux hard links to files, not as symlinks or
  copies. Both Windows volume restrictions and host filesystem restrictions
  apply. Native filesystem equality alone does not prove that two virtual
  drives represent the same Windows volume. If the virtual-volume rule cannot
  be established, leave that operation unsupported rather than assume it.
  Handle an existing symbolic-link target according to the selected Windows
  operation; do not accidentally hard-link the Linux symlink itself.
- For product-created symbolic links and junctions, retain the Windows target
  information needed to resolve them through the current session's virtual
  mappings. The native symlink contains a Linux target usable by Linux
  programs. If mappings later differ, Linux programs still see that native
  target; do not claim they use the product's virtual mappings. The product
  must not silently follow a different target when it cannot honor its own
  virtual target, and must enforce exclusions through every link.
- Operations that act on a link itself, including removing the link, must not
  delete its target. Operations that follow links, copying, recursive
  traversal, dangling targets and link loops follow the documented Windows
  behavior for the specific operation and profile. Detect loops and report
  errors; do not escape exclusions or silently select another target.

### Persistent link metadata

Store the product-created kind and any Windows target data needed above in
per-user, per-host [persistent link state](../04-shared-state/01-state-files.md).
All sessions of the same user share it, and it survives a machine restart.
It does not change Linux file contents, grant permissions or make other Linux
applications understand Windows link types. A different user without access to
that state sees the link using the ordinary untracked-link rules.

Bind metadata to the link itself, not just its pathname, and validate identity
before using it. A pathname or a device/inode pair by itself is insufficient:
renames, deletion, replacement and identifier reuse must never give an
unrelated entry an old junction or symbolic-link type. Use a verifiable
filesystem identity where supported; if identity cannot be verified, do not
apply the record and use the untracked-link rules. Product-managed renames
and moves preserve valid type information where possible; external changes
must never cause a stale record to be treated as authoritative. A native copy
is a new entry and is not automatically assigned the old record.

Creation must not report success for a requested Windows link type if the
necessary durable metadata cannot be recorded and validated. Coordinate
filesystem and state updates so concurrent sessions and interruptions cannot
attach metadata to another object. If a failed operation leaves an object
behind, report the partial result explicitly; never remove a replacement
created by another process during cleanup. Unknown state versions, unsafe
ownership, permission failures and unavailable persistent identity must be
handled explicitly, not silently treated as a successful junction creation.

The Linux implementation binds a record to the symlink's device, inode and
change time. Readers must recheck the current metadata against all three
values before honoring the stored Windows kind or target. A stale record is
ordinary untracked-link data, not a junction or typed symbolic link.

### Acceptance and sources

Use isolated, timeout-bounded tests for product-created and pre-existing
links; file, directory, missing, inaccessible and changing targets; relative
and absolute targets; links through overlapping mounts and exclusions; loops;
case collisions; hard-link identity and mutations; and removal without
deleting targets. Cover two sessions and users, restart and state recovery,
product and external renames, copies, replacement, inode reuse, concurrent
operations, and unsupported or unavailable metadata. Confirm Linux programs
see genuine native symlinks and hard links. Windows-specific command results
and formatting need the normal reference fixtures and flag workflow.

Sources consulted 2026-12-30: Microsoft
[MKLINK](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/mklink),
[hard links and junctions](https://learn.microsoft.com/en-us/windows/win32/fileio/hard-links-and-junctions),
[symbolic links](https://learn.microsoft.com/en-us/windows/win32/fileio/symbolic-links),
[creating symbolic links](https://learn.microsoft.com/en-us/windows/win32/fileio/creating-symbolic-links),
[symbolic-link effects on file functions](https://learn.microsoft.com/en-us/windows/win32/fileio/symbolic-link-effects-on-file-systems-functions),
and [DIR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/dir).
These sources do not replace per-command reference tests.

**Acceptance:** Shared filesystem contract tests run on all platforms;
tests cover exact and ambiguous case matches, wildcard corner cases,
permissions, links, metadata and unsupported operations. No collision selects
an arbitrary unintended file.
