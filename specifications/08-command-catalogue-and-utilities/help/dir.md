# DIR

**Status:** Modern Windows CMD reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/dir)

**Windows 95 observation:** Only the latter part of the reference help was
visible; its complete switch set has not yet been captured. The options
below come from modern documentation and must not be assumed to exist in
Windows 95. See [reference observations](../windows-95-reference-observations.md).

List directory entries and, unless a compact format is selected, their
metadata and storage totals.

```text
DIR [drive:][path][pattern] [options]
```

Patterns may include `*` and `?`; more than one name may be supplied. The
reference's wildcard matching can include short names, so ordinary host glob
rules are not necessarily equivalent.

| Option | Modern Windows reference meaning |
|---|---|
| `/P` | Pause between screens. |
| `/W`, `/D` | Wide listing; `/D` orders entries by column. |
| `/B` | Bare names, without the normal detail and summary. |
| `/S` | Include matching entries in subdirectories. |
| `/A[:attributes]` | Filter attributes; without a filter include hidden and system entries. Prefix a letter with `-` to exclude it. |
| `/O[:order]` | Sort by name `N`, extension `E`, directories first `G`, size `S`, or date `D`; prefix `-` to reverse an ordering. |
| `/T[:field]` | Select creation `C`, access `A`, or write `W` time. |
| `/Q` | Show ownership. |
| `/L` | Use lowercase names. |
| `/N`, `/X` | Long layout; `/X` additionally displays available short names. |
| `/C`, `/-C` | Enable or disable digit-group separators. |
| `/4` | Show four-digit years. |
| `/R` | Show alternate data streams. |
| `/?` | Show command help. |

Attribute selectors include `D` directory, `H` hidden, `S` system,
`L` reparse point, `R` read-only, `A` archive and `I` not indexed. Without
`/A`, hidden and system entries are normally omitted.

```text
DIR *.txt /B
DIR C:\work /A:H
DIR /S /O:N
```

## Compatibility and tests

Linux hidden-file behavior follows the separately agreed
[attribute model](../../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).
Owners, short names, alternate streams, sorting and timestamps require
platform-specific decisions. Test attribute filters, wildcard edge cases,
empty results, ordering, recursion and paging against the selected reference,
including redirected output and timeout-bounded input.

Measured layout, switches and error texts on Windows 11 are in
[windows-11-dir-observations.md](../windows-11-dir-observations.md). `dir /b /s`
prints full paths without a trailing backslash.
