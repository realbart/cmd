# DEL / ERASE

**Status:** Modern Windows CMD reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/del)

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

Test only in disposable directories. Verify prompting, default attribute
selection, missing files, read-only and hidden entries, wildcard semantics,
recursion, symlinks, errors and exit status against each pinned profile.
Linux attribute semantics require the agreed product model and further
decisions; `/F` must not bypass host permissions.
