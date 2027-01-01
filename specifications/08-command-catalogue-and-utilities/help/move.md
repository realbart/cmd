# MOVE

**Status:** Initial same-filesystem single-file subset; full wildcard, prompt
and directory behavior not implemented or validated against MS-DOS 6.22.
[Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/move)

**Windows 95 observation:** Only a partial help screen was captured; test
the complete grammar and overwrite behavior before treating the modern
description below as a Windows 95 specification. See
[reference observations](../windows-95-reference-observations.md).

Move files to another location, or move or rename a directory.

```text
MOVE [/Y | /-Y] source target
```

`/Y` suppresses overwrite confirmation; `/-Y` requests it. `COPYCMD` may set
the default, and batch execution affects default prompting. `/?` shows help.
The reference warns that moving encrypted files to a volume without the
relevant encryption support fails.

```text
MOVE report.txt archive\
MOVE /-Y *.log logs\
```

## Compatibility and tests

## Implemented

- `MOVE source target` renames or moves one regular file through virtual-path
  resolution.
- Quoted paths and case-insensitive lookup are accepted.
- An existing target directory receives the source basename.
- A successful move prints `        1 file(s) moved.` and sets status 0.
- Existing target files are refused without overwriting; missing operands,
  missing source, directory source, symlink source and cross-filesystem moves
  report an error and set status 1.
- `MOVE /?` and `HELP MOVE` share one help page.

## Still open

- `/-Y` asks before replacing an existing regular target; a negative answer
  leaves source and target unchanged.
- Multiple explicit sources.
- Cross-filesystem directory moves first preflight the complete tree and reject
  symlinks/special entries. They copy regular files through the shared COPY
  primitive and remove the source only after the full destination tree exists.
- One source wildcard moves matching files/directories into an existing
  directory.
- Same-filesystem symbolic links are moved as link entries, not followed.
  Product-created link metadata is refreshed after the rename. Cross-filesystem
  link moves remain open.
- A wildcard includes symlink entries for same-filesystem moves and never
  traverses their targets.
- Exact overwrite, permission and partial-failure behavior.

## Implemented

- `/Y` permits replacing an existing regular target file.
- One regular directory can be renamed or moved into an existing directory on
  the same filesystem.
- One regular file can move across host filesystems. The destination is copied
  through the shared COPY primitive and the source is removed only after the
  complete copy succeeds.
- A directory can move across host filesystems when the full preflight passes.
  A failure after copying begins reports the partial destination explicitly.

**Acceptance:** Disposable tests cover quoted paths, rename, move into a
directory, unchanged source on refusal/failure, status and the measured success
line. Direct and external help are byte-identical.

Test file and directory moves, wildcards, overwrite prompts, cross-filesystem
behavior, failures, timestamps, interruption and exit status against each
selected profile. Do not equate Unix rename semantics with all Windows
behaviors. Attribute transfer and external changes remain open decisions.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 5).

- Moving a file prints `        1 file(s) moved.`, also when the target is a
  directory written with a trailing backslash (`move w\f3.dat w\a\`).
- Moving or renaming a directory prints `        1 dir(s) moved.`.
- A missing source prints `The system cannot find the file specified.`,
  level 1.
