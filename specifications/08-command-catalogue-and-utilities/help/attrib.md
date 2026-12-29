# ATTRIB

**Status:** Modern Windows reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/attrib)

**Windows 95 observation:** The `ATTRIB /?` screen visible on 2026-12-28 in
the [PCjs Windows 95 4.00.950 machine](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/)
lists `R`, `A`, `S`, `H` and `/S`. It does not list the other modern
attribute letters or `/D` and `/L` below. This observation does not establish
the behavior of unlisted options.

Display or change attributes on files and directories.

```text
ATTRIB [attribute changes] [drive:][path][name] [/S [/D] [/L]]
```

Use `+` to set and `-` to clear an attribute. A name can contain wildcards.
Without arguments, the reference lists attributes in the current directory.

| Letter | Modern Windows reference attribute |
|---|---|
| `R`, `A` | Read-only; archive. |
| `S`, `H` | System; hidden. |
| `O`, `I` | Offline; not content indexed. |
| `X` | Scrub. |
| `P`, `U` | Pinned; unpinned. |
| `B` | SMR blob. |

`/S` includes matching items in subdirectories, `/D` includes directories,
and `/L` acts on a symbolic link rather than its target. `/?` shows help.
The reference requires system and hidden attributes to be cleared before
changing other attributes on such files.

```text
ATTRIB +H secret.txt
ATTRIB -H .visible
ATTRIB -R *.log /S
```

## Compatibility and tests

The agreed Linux hidden-attribute behavior is specified
[separately](../../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).
Other attributes, persistence, symlinks and permissions are not resolved by
this draft. Test each supported attribute, combinations, wildcards, shared
sessions, recursion, errors and machine restart with bounded timeouts.
