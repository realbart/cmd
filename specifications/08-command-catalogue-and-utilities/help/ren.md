# REN / RENAME

**Status:** Modern Windows CMD reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/ren)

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

## Compatibility and tests

Verify wildcard substitutions, directories, missing and existing targets,
case-only changes, case-colliding host names, errors and status. Hidden
attribute behavior after rename is still an
[open decision](../../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).
