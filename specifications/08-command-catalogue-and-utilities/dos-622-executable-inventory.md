# MS-DOS 6.22 executable inventory

This is the priority research inventory requested by the user: every file with
extension `.EXE`, `.EX_`, `.CO_` or `.COM` in the
[PCjs MS-DOS 6.22 disk listings](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/).
The user's pasted listing covers the seven numbered disks; the linked page
also contains a supplemental disk and a boot disk, included explicitly below.
Checked against the page on 2026-12-28: **81 distinct basenames and 188
disk-entry occurrences** across nine listings.

This is a file inventory, not a verified list of interactive commands.
Installers, resident programs, graphical utilities and helpers are included
because they match the requested extensions. `.EX_` and `.CO_` are recorded
as listed, not presented as directly runnable installed files. A basename may
have several listed variants; installed names, dependencies, availability and
Windows 95 behavior still need research. For each confirmed DOS command,
its DOS 6.22 arguments and flags have priority within the active command scope;
the [scope order](README.md#implementation-order) defers broad external work.
Their default behavior
follows current Microsoft Windows documentation where applicable. Legacy
behavior must not be inferred from modern documentation or vice versa.

The Microsoft column links **exact-name entries** in the
[Windows commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands)
as checked on 2026-12-28. These are modern references, not proof of historical
equivalence. `—` means no exact-name entry was found in that index, not that
Microsoft has no documentation elsewhere. `COMMAND` is not silently equated
with modern `CMD`.

Disk codes: `12/1`–`12/4` are 1.2 MB distribution disks; `144/1`–`144/3`
are 1.44 MB distribution disks; `144/S` is the 1.44 MB supplemental disk;
`12/B` is the separately listed 1.2 MB boot disk. The numbered disks
correspond to the supplied paste; the other two codes are additional source
listings. Each location is paired with the exact extension shown.

| Basename | Listed extensions and disk locations | Microsoft index |
|---|---|---|
| ADOS | `.CO_`: 144/S | — |
| AM | `.EXE`: 144/S | — |
| APPEND | `.EX_`: 12/2, 144/2; `.EXE`: 12/B | [APPEND](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/append) |
| ASSIGN | `.CO_`: 144/S; `.COM`: 12/B | [ASSIGN](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/assign) |
| ATTRIB | `.EXE`: 12/1, 144/1, 12/B | [ATTRIB](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/attrib) |
| BACKUP | `.EX_`: 144/S; `.EXE`: 12/B | — |
| CHKDSK | `.EXE`: 12/1, 144/1, 12/B | [CHKDSK](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/chkdsk) |
| CHOICE | `.COM`: 12/2, 144/2, 144/S, 12/B | [CHOICE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/choice) |
| COMMAND | `.COM`: 12/1, 144/1, 12/B | — |
| COMP | `.EX_`: 144/S; `.EXE`: 12/B | [COMP](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/comp) |
| CV | `.COM`: 144/S | — |
| DEBUG | `.EXE`: 12/1, 144/1, 12/B | — |
| DEFRAG | `.EXE`: 12/2, 144/1 | [DEFRAG](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/defrag) |
| DELTREE | `.EX_`: 12/2, 144/2; `.EXE`: 12/B | — |
| DISKCOMP | `.CO_`: 12/2, 144/2; `.COM`: 12/B | [DISKCOMP](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/diskcomp) |
| DISKCOPY | `.CO_`: 12/2, 144/2; `.COM`: 12/B | [DISKCOPY](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/diskcopy) |
| DOSKEY | `.CO_`: 12/2, 144/2; `.COM`: 12/B | [DOSKEY](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/doskey) |
| DOSSHELL | `.CO_`: 144/S; `.EX_`: 144/S | — |
| DOSSWAP | `.EX_`: 144/S | — |
| DRVSPACE | `.EXE`: 12/2, 144/2 | — |
| EDIT | `.COM`: 12/1, 144/1 | [EDIT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/edit) |
| EDLIN | `.EXE`: 144/S, 12/B | — |
| EMM386 | `.EX_`: 12/2, 144/1; `.EXE`: 12/B | — |
| EXE2BIN | `.EX_`: 144/S; `.EXE`: 12/B | — |
| EXPAND | `.EXE`: 12/1, 144/1, 144/S | [EXPAND](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/expand) |
| FAKEMOUS | `.COM`: 144/S | — |
| FASTHELP | `.EX_`: 12/3, 144/2 | — |
| FASTOPEN | `.EX_`: 12/3, 144/2 | — |
| FC | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [FC](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fc) |
| FDISK | `.EXE`: 12/1, 144/1, 12/B | — |
| FIND | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [FIND](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/find) |
| FORMAT | `.COM`: 12/1, 144/1, 12/B | [FORMAT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/format) |
| GET_FUNC | `.COM`: 144/S | — |
| GRAFTABL | `.CO_`: 144/S; `.COM`: 12/B | [GRAFTABL](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/graftabl) |
| GRAPHICS | `.CO_`: 12/3, 144/2; `.COM`: 12/B | — |
| HELP | `.COM`: 12/3, 144/2 | [HELP](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/help) |
| INTERLNK | `.EX_`: 12/3, 144/2 | — |
| INTERSVR | `.EX_`: 12/3, 144/2 | — |
| JOIN | `.EX_`: 144/S; `.EXE`: 12/B | — |
| KEYB | `.COM`: 12/1, 144/1, 12/B | — |
| LABEL | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [LABEL](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/label) |
| LOADFIX | `.CO_`: 12/3, 144/2; `.COM`: 12/B | — |
| MEM | `.EX_`: 12/1, 144/1; `.EXE`: 12/B | — |
| MEMMAKER | `.EXE`: 12/3, 144/2 | — |
| MIRROR | `.CO_`: 144/S | — |
| MODE | `.CO_`: 12/3, 144/2; `.COM`: 12/B | [MODE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/mode) |
| MORE | `.COM`: 12/3, 144/2, 12/B | [MORE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/more) |
| MOUSE | `.COM`: 12/B | — |
| MOVE | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [MOVE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/move) |
| MSAV | `.EXE`: 12/4, 144/3 | — |
| MSBACKUP | `.EX_`: 12/3, 144/2 | — |
| MSCDEX | `.EXE`: 12/2, 144/1 | — |
| MSD | `.EXE`: 12/2, 144/2 | — |
| MSHERC | `.CO_`: 144/S | — |
| MWAV | `.EX_`: 12/4, 144/3 | — |
| MWAVTSR | `.EX_`: 12/4, 144/3 | — |
| MWBACKUP | `.EX_`: 12/4, 144/3 | — |
| MWUNDEL | `.EX_`: 12/4, 144/3 | — |
| NLSFUNC | `.EXE`: 12/1, 144/1, 12/B | — |
| POWER | `.EX_`: 12/3, 144/2 | — |
| PRINT | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [PRINT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/print) |
| PRINTFIX | `.COM`: 144/S | — |
| QBASIC | `.EXE`: 12/1, 144/1 | — |
| REPLACE | `.EX_`: 12/1, 144/1; `.EXE`: 12/B | [REPLACE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/replace) |
| RESTORE | `.EX_`: 12/1, 144/1; `.EXE`: 12/B | — |
| SCANDISK | `.EXE`: 12/1, 144/1 | — |
| SETNAME | `.EX_`: 144/S | — |
| SETUP | `.EXE`: 12/1, 144/1 | — |
| SETVER | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | — |
| SHARE | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | — |
| SIZER | `.EX_`: 12/3, 144/2 | — |
| SMARTDRV | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | — |
| SMARTMON | `.EX_`: 12/3, 144/2 | — |
| SORT | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [SORT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/sort) |
| SUBST | `.EX_`: 12/3, 144/2; `.EXE`: 12/B | [SUBST](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/subst) |
| SYS | `.COM`: 12/1, 144/1, 12/B | — |
| TREE | `.CO_`: 12/3, 144/2; `.COM`: 12/B | [TREE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tree) |
| UNDELETE | `.EXE`: 12/4, 144/3 | — |
| UNFORMAT | `.COM`: 12/3, 144/2 | — |
| VSAFE | `.CO_`: 12/4, 144/3 | — |
| XCOPY | `.EX_`: 12/1, 144/1; `.EXE`: 12/B | [XCOPY](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/xcopy) |

## What this inventory does not include

- Internal `COMMAND.COM` commands such as `COPY` and `DIR` are not separate
  disk files and must be inventoried independently. See the
  [candidate catalogue](command-catalogue.md) and
  [COMMAND reference](help/command.md).
- Other file extensions, including drivers, support files and batch files,
  are outside this exact extension-filtered inventory.
- No implementation, complete documentation, installed Windows 95
  availability, or behavioral equivalence is claimed. Existing original
  [help drafts](help/README.md) and
  [Windows 95 observations](windows-95-reference-observations.md) provide
  separate research evidence.
