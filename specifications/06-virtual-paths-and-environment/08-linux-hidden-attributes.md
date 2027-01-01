# Linux hidden attributes

## Agreed behavior

Linux desktop and shell tools commonly treat names beginning with `.` as
hidden by convention; the filename itself is not a Windows hidden attribute.
For files and directories observed on Linux, the product exposes this default:

- A name beginning with `.` is hidden.
- Any other name is not hidden.
- An entry newly created through the product is **not hidden by default**,
  even if its name begins with `.`. This exception applies only when a new
  entry was actually created; opening or overwriting an existing entry does
  not automatically make it newly created.
- `ATTRIB +H` and `ATTRIB -H` set and clear the effective hidden attribute.
  Store an exception only when the effective attribute differs from the
  filename-based default.

The exception database is [shared state](../04-shared-state/01-state-files.md):
all sessions see it and it lasts until the machine restarts, after which
existing files again follow the filename default. A future
version may offer configurable persistence, but persistence is not part of
this version.

The attribute affects product behavior such as `ATTRIB`, `DIR` and documented
file-selection switches. Wildcard selection in COPY, MOVE, REN, TYPE and FOR
excludes effective-hidden entries by default; explicit paths remain usable.
It does not rename files, change permissions, or
change how unrelated Linux programs interpret dot-prefixed names. On Windows,
use the actual supported Windows hidden attribute instead of applying the
Linux filename rule.

## Identity decision

An exception is bound to the entry's device, inode and ctime. A record applies
only when all three values match the current `lstat` identity. Deletion,
replacement or external change therefore leaves the stale record unusable and
falls back to the dot-name default. Product REN/MOVE refresh ctime for tracked
entries in the same atomic state operation after the rename.

Hard links are distinct directory entries but share inode/ctime; this identity
is intentionally filesystem-object identity rather than pathname identity.
Symlinks use the symlink inode itself and never follow the target.

## Acceptance tests

**Acceptance:** The following scenarios pass.

All tests use isolated temporary files and bounded timeouts.

1. A pre-existing `.existing` is hidden; a pre-existing `normal` is not.
2. A `.created` newly made by the product is not hidden; `ATTRIB +H` hides it,
   and `ATTRIB -H` makes it visible again.
3. `ATTRIB +H normal` hides a non-dot entry and `ATTRIB -H` restores the
   filename default. Two sessions observe the same effective attributes.
4. Plain `DIR` and hidden-attribute filtering reflect the effective attribute
   according to the selected command profile. An external Linux listing is
   not claimed to honor this product-only attribute.
5. State of an earlier boot is ignored: `.created` then follows the dot-name
   default, and `normal` the non-dot default.
6. Opening or overwriting an existing hidden dot entry does not erase its
   existing effective hidden state merely by being opened.
7. Once identity behavior is decided, test internal and external rename,
   cross-directory move, deletion/replacement, hard links, symlinks,
   concurrent access and stale-entry cleanup against that decision.

Reference: [Microsoft ATTRIB](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/attrib)
and [Microsoft DIR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/dir).
