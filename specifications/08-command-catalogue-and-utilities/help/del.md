# DEL / ERASE

**Status:** Initial single-file subset; full wildcard, prompt and attribute
behavior not implemented or validated against MS-DOS 6.22.
[Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/del)

**Windows 95 observation:** The reference help lists `/P`. The other options
below are from modern documentation and are not established for Windows 95.
See [reference observations](../windows-95-reference-observations.md).

Delete files. `ERASE` is the alternative command name. Deletion is destructive.

```text
DEL [options] names
ERASE [options] names
```

Names may include paths and wildcards. Specifying a directory selects its
files; it is not the command for removing the directory itself.

| Option | Modern Windows reference meaning |
|---|---|
| `/P` | Confirm each deletion. |
| `/F` | Force deletion of read-only files. |
| `/S` | Also act on matching files in subdirectories. |
| `/Q` | Suppress confirmation in quiet mode. |
| `/A[:attributes]` | Select files by attributes. |
| `/?` | Show command help. |

Attribute selectors include `R` read-only, `H` hidden, `I` not indexed,
`S` system, `A` archive and `L` reparse point; `-` negates a selector.
Broad wildcards can select unexpected files, particularly where short-name
matching is available. Preview patterns with `DIR`, but do not assume that
the preview replaces confirmation or eliminates races.

```text
DEL /P old.log
ERASE /A:H *.tmp
```

## Compatibility and tests

## Implemented

- `DEL name` and `ERASE name` delete one existing regular file.
- One filename pattern containing `*` or `?` deletes all matching regular
  files in one directory, in case-folded order. Directory and symlink matches
  are skipped.
- Multiple explicit names and patterns are processed in command-line order.
  A quoted path is one operand.
- A directory operand selects its direct regular-file entries. Without `/Q` it
  asks `<full virtual path>\*, Are you sure (Y/N)?` once before deleting;
  `/Q` suppresses that directory-level confirmation.
- Symbolic links are selected as entries. Deleting one removes the link itself
  with no traversal and leaves its target unchanged.
- Paths may be quoted and use the normal virtual-drive and case-insensitive
  resolution.
- A successful deletion is silent and sets status 0.
- A missing operand prints `The syntax of the command is incorrect.` and sets 1.
- A missing file, directory, or unrepresentable path reports an error and sets
  1 without deleting anything.
- `DEL /?`, `ERASE /?`, `HELP DEL` and `HELP ERASE` share one help page.

## Still open

- Recursive wildcards and directory traversal through a symlink.
- Read-only attributes and recovery
  from partial multi-file operations.
- `/Q` is accepted and suppresses the prompt policy; the implemented subset was
  already non-interactive. `/F` is accepted but does not bypass host Unix
  permissions.
- `/S` recursively applies the one filename pattern in visible subdirectories.
  Symlinks are not followed.
- `/A` includes hidden matches, `/A:H` selects effective-hidden entries and
  `/A:-H` selects visible entries. Without `/A`, wildcard and recursive
  selection excludes hidden entries. Explicit names are not attribute-filtered.
- `/P` asks once per selected regular file. `Y` or `YES` confirms; an empty,
  negative or incomplete answer does not delete that file. `/Q` suppresses the
  prompt by quiet policy and therefore takes precedence when both are present.

**Acceptance:** Tests run only in disposable directories and prove case-insensitive
path resolution, aliases, quoted paths, missing operands/files and directory
refusal. Wildcard tests verify selection, skipped directories/symlinks, stable
ordering and silent status 0. Help entry points are byte-identical. No native
host deletion command is used.

Test only in disposable directories. Verify prompting, default attribute
selection, missing files, read-only and hidden entries, wildcard semantics,
recursion, symlinks, errors and exit status against each pinned profile.
Linux attribute semantics require the agreed product model and further
decisions; `/F` must not bypass host permissions.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 5) and round 1.

- Deleting existing files is silent. `del w\*.txt` removes all matches.
- Naming a directory asks `<full path>\*, Are you sure (Y/N)? ` without a line
  break; with empty standard input nothing is deleted and the level is 0.
- A name that matches nothing prints `Could Not Find <full path>` with error
  level 0 (the full path is the resolved path, not the text typed).
- `del` without arguments prints `The syntax of the command is incorrect.`,
  level 1.
- The read-only and `/f` behavior is still unmeasured: the planned case
  tested a file that had been renamed earlier.
