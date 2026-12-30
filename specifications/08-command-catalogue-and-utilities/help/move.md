# MOVE

**Status:** Modern Windows CMD reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/move)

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
