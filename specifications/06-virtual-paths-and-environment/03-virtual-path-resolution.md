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

The same abstraction owns directory enumeration. It resolves the listed
directory once, enumerates its native entries, and returns only entries whose
child path is still visible through the same mapping/exclusion table. It also
synthesizes direct virtual child directories from deeper explicit mounts whose
native roots are outside the enumerated native directory. Latest mount or
exclusion wins by case-folded child name. Each
visible entry carries one common metadata record: name, normalized kind, byte
size and modified, created and accessed timestamps where the platform supports
them. Unsupported metadata fields remain explicitly unavailable rather than
fabricated.
Commands consume that common enumeration and apply only command-specific
selection (wildcards, attributes, directories/files) and presentation. TREE
and future native command modules must use this host filesystem service rather
than reimplementing mount visibility or traversing native roots independently.
The native module ABI exposes only the virtual-path enumeration callback, never
the underlying native directory path.

Tree-copy commands such as XCOPY consume this same enumeration and delegate
each selected file transfer to the shared COPY primitive. They may add
traversal, directory creation, filtering and presentation policy, but not a
parallel mount/path/copy engine.

When a configured native mount root contains `..`, resolve it at session
initialization using the filesystem, following symlinks before their parent
components. Store the resulting directory for both translations. Other mount
roots retain their supplied spelling and existing symlink behavior.

Link classification, traversal and persistent product-created link types are
specified under [Linux links](04-filesystem-compatibility.md#linux-links-in-the-windows-view).

## Optional access to otherwise invalid names

The user proposes a Bat-specific `EnablePosixNames` mode for native filenames
containing characters forbidden in Windows names. Directory listings should
show these names even while the mode is disabled. Access using such names
requires the mode to be enabled and the path to be enclosed in double quotes.

`C:` always denotes the drive, including when quoted. To name a local
directory literally called `C:`, use `".\C:"` with the mode enabled; unquoted
`.\C:` is not accepted. The same distinction applies to other drive letters.
An explicit mount can already expose a native directory through an otherwise
valid Windows name.

This mode is not implemented and is not a Windows or Wine flag or behavior
claim. Its configuration and lifetime remain to be designed, as does a
representable syntax for a filename containing a double quote. Do not give
this mode priority over existing work merely because it was newly specified.
Define interactions with wildcard matching, redirection, caret escaping and argument
translation before implementing them; do not silently access a different
file. The mode cannot make `:` escapable in a Linux-native PATH entry.
Test disabled and enabled access, listings, quoted and unquoted names, drive
ambiguity, mappings and collisions. Until then, the interim warning and
preservation rule below remains in effect.

## Linux names containing a colon

How Windows and Wine expose Linux names such as `C:` or `a:b` is undecided.
Until the proposed mode is implemented and that behavior is researched, when
a known native path cannot be represented as a Windows path because a
component contains `:`, warn and leave that individual path untranslated;
do not silently select a different path. A mount may make the same native
path representable under a valid Windows name, in which case use that mapping
normally. This temporary rule does not apply just because a name contains
`^`, which is legal in Windows names.

The untranslated value is not a valid Windows path merely because it was
preserved. PATH lists have additional separator constraints: if a Linux PATH
entry cannot be represented without ambiguity, warn and omit that entry as
specified in [environment import](05-environment-import.md). Do not expose
environment values in warnings. Configurable warning verbosity remains future
work.

This warning for individual paths is a requirement, not a claim about the
current implementation. The user reports that Wine `dir` shows such names
while `type` and Notepad cannot open them; this has not been independently
verified. Research real Windows/WSL and Wine separately, including `dir`,
`type`, direct file APIs and possible 8.3 names such as `~1`, with bounded
repeatable tests and recorded versions. Do not assume an 8.3 alias exists or
is valid for a WSL name: short-name generation can be disabled. Determine
whether any observed aliases preserve identity and handle collisions before
using them.

## WSL paths and UNC names

The user requires a way for `bat` to work with Windows paths to WSL files,
such as `\\wsl$\Ubuntu\home\user\file` and
`\\wsl.localhost\Ubuntu\home\user\file`. This is a requirement, not an
implemented feature: the current resolver rejects UNC paths.
[Microsoft's WSL filesystem documentation](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
(accessed 2026-12-30) describes Windows access via `\\wsl$`. Wine is a
separate implementation; its support for these names and their aliases has
not been verified and must not be assumed.

On native Windows, use an available WSL UNC provider without redirecting the
path to a different distribution. On Linux, provide a way to associate a
distribution name with an explicitly chosen accessible native root, so a
WSL-style path can be used even without a Windows UNC provider. The
configuration interface and any automatic discovery require further design;
do not infer that an arbitrary distribution name means the local `/`. Apply
the normal mappings, exclusions, permissions and case-collision rules.
Unknown, unavailable or ambiguous destinations must fail clearly rather than
resolve elsewhere. The two WSL namespace forms must refer to the same
configured distribution where both are supported; other UNC servers and
shares remain separate and must not be treated as WSL.

Acceptance requires bounded tests for both forms, multiple distinct
distributions, missing mappings, inaccessible and excluded paths, case
collisions, and paths passed across the native-process boundary. Record real
Windows/WSL and Wine versions and results separately; unavailable platforms
are untested, not passed. General UNC enumeration and command-specific UNC
behavior remain to be researched.

**Acceptance:** Round-trip mapped paths where unambiguous; test overlapping
roots, root boundaries (`/foo` versus `/foobar`), drive-relative paths,
quoted names, symlinks, missing drives and cross-drive `CD`. Unmapped or
ambiguous paths never silently become a different directory.
