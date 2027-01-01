# Command help drafts

These are original English help and reference notes, based on the cited
documentation, not transcripts of Microsoft command output. Each page labels
its reference version and separates observed Windows 95 help from historical
research leads and modern Windows CMD documentation. No product command has
been implemented merely because it appears here.

Outside the early CMD startup and optional proof-of-concept exceptions in the
[active command scope](../README.md#implementation-order), the PCjs MS-DOS
6.22 listings are the first-priority research subset. Within
commands present in DOS 6.22, its arguments and flags are implemented before
later-only options, followed by Windows 95 additions. The Microsoft Windows
Commands pages are the ultimate reference for default behavior. Each command
requires historical reference checks and explicit profile differences before
any DOS-specific help is published.
Draft options are reference targets, not claims that the product implements
them; unsupported capabilities must eventually be indicated in product help.

- [CMD startup parameters](cmd.md)
- [COPY](copy.md)
- [DIR](dir.md)
- [DEL / ERASE](del.md)
- [REN / RENAME](ren.md)
- [ATTRIB](attrib.md)
- [MOVE](move.md)
- [CALL](call.md)
- [FOR](for.md)
- [IF](if.md)
- [GOTO](goto.md)
- [SHIFT](shift.md)
- [CHOICE](choice.md)
- [XCOPY](xcopy.md)
- [FIND](find.md)
- [FC](fc.md)
- [SUBST](subst.md)
- [SORT](sort.md)
- [MORE](more.md)
- [CHCP](chcp.md)
- [COMMAND and CMD](command.md)
- [ECHO](echo.md)
- [SET](set.md)
- [CD / CHDIR](cd.md)
- [EXIT](exit.md)
- [SETLOCAL / ENDLOCAL](setlocal.md)
- [REM](rem.md)
- [MD / MKDIR](md.md)
- [RD / RMDIR](rd.md)
- [TYPE](type.md)
- [TREE](tree.md)
- [HELP](help.md)
- [Drive switching](drive-switching.md)
- `MKLINK /H` creates native hard links; symbolic links and junctions remain
  blocked on durable link metadata.
