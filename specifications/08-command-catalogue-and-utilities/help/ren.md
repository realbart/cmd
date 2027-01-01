# REN / RENAME

**Status:** Initial one-name file-or-directory subset.
[Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/ren)

**Windows 95 observation:** Help returned to the prompt; wildcard and
collision behavior still need direct tests. See
[reference observations](../windows-95-reference-observations.md).

Change the name of a file or directory without moving it to another directory.
`RENAME` is the alternative command name.

```text
REN [drive:][path]old-name new-name
RENAME [drive:][path]old-name new-name
```

Both names can contain wildcards. The target is a name in the original
directory, not a path or a different drive. Existing targets and wildcard
substitution require reference-compatible handling.

```text
REN draft.txt final.txt
REN *.bak *.old
```

`/?` displays help.

## Implemented

- `REN old-name new-name` and `RENAME` rename one file or directory.
- A case-only destination renames the existing entry without treating it as a
  collision on case-sensitive hosts.
- The source uses normal virtual path and case-insensitive lookup.
- The destination must be one name in the source directory; a drive or path
  separator is rejected.
- Existing destinations are not overwritten. Success is silent and status 0.
- Wildcard matches include symlink entries and never follow their targets.
- `REN /?` and `HELP REN` use command-owned help.

## Still open

- Wildcards spanning multiple ambiguous captures and historical short-name
  substitution rules.
- Exact collision and host attribute behavior.
- Platform-specific permission and cross-device error normalization.

## Compatibility and tests

Verify wildcard substitutions, directories, missing and existing targets,
case-only changes, case-colliding host names, errors and status. Hidden
attribute behavior after rename is still an
[open decision](../../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 5).

- `ren w\f1.txt h1.txt` renames silently; the new name is a name only.
- A path in the new name (`ren w\f2.txt w\h2.txt`) prints `The syntax of the
  command is incorrect.`, level 1.
- Wildcards work: `ren w\*.dat *.bak`.
- A missing source prints `The system cannot find the file specified.`,
  level 1. `ren w` (one argument) prints `The syntax of the command is
  incorrect.`, level 1.
