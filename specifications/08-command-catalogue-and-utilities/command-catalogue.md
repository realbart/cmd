# Preliminary command catalogue

This is a research queue, **not** a verified list of Windows 95 components.
Internal/external classification must be determined for the pinned reference,
not inferred from a similarly named modern tool. `CONFIG.SYS` directives and
drivers are inventoried separately from interactive commands.

| Family | Candidates to research | Initial acceptance focus |
|---|---|---|
| Prompt and control | `BREAK`, `CALL`, `CHCP`, `CLS`, `CTTY`, `ECHO`, `EXIT`, `FOR`, `GOTO`, `IF`, `PAUSE`, `REM`, `SHIFT` | Interactive vs batch behavior, control flow, errors and code pages |
| Environment and directories | `CD`/`CHDIR`, `MD`/`MKDIR`, `PATH`, `PROMPT`, `RD`/`RMDIR`, `SET`, drive switching | Per-drive CWD, environment isolation, path resolution |
| Files and display | `COPY`, `DEL`/`ERASE`, `DIR`, `MOVE`, `REN`/`RENAME`, `TYPE`, `VER`, `VERIFY`, `VOL`, `DATE`, `TIME` | Wildcards, confirmation, attributes, output and side effects |
| File/text utilities | `ATTRIB`, `COMP`, `DELTREE`, `FC`, `FIND`, `MORE`, `REPLACE`, `SORT`, `TREE`, `XCOPY` | On-disk execution, switches, streams and status |
| Shell utilities | `CHOICE`, `COMMAND`, `DOSKEY`, `HELP`, `SUBST`, `EDIT`, `MODE`, `LABEL` | Correct historical syntax, terminal state and mapping behavior |
| Disk, memory and system | `CHKDSK`, `DEBUG`, `DEFRAG`, `DISKCOMP`, `DISKCOPY`, `FDISK`, `FORMAT`, `MEM`, `SCANDISK`, `SYS`, `UNDELETE` | Availability and safe, explicitly scoped platform behavior |
| Other historical leads | `APPEND`, `ASSIGN`, `BACKUP`, `EXPAND`, `FASTHELP`, `GRAFTABL`, `GRAPHICS`, `INTERLINK`, `INTERSVR`, `JOIN`, `KEYB`, `LOADFIX`, `LOADHIGH`/`LH`, `MSCDEX`, `NLSFUNC`, `POWER`, `PRINT`, `RESTORE`, `SETVER`, `SHARE` | Whether the pinned edition includes each; host dependencies |

Research modern additions separately: `CMD`, `SETLOCAL`, `ENDLOCAL`, `PUSHD`,
`POPD`, `START`, `ASSOC`, `FTYPE`, `COLOR`, `TITLE`, `FINDSTR`, `WHERE`,
`TIMEOUT`, `MKLINK`, `FSUTIL` and modern `FOR`/`SET` extensions. Their presence, syntax and
internal/external status must be tied to the selected Windows CMD version.
`MKLINK` is now an explicitly promoted user priority rather than an ordinary
modern research lead; creation remains dependent on the persistent-link
metadata contract.

The user's initial focus includes `ECHO`, `CD`/`CHDIR`, `DIR`, `COPY` and
`MOVE`; other requested candidates include `MD`/`MKDIR`, `RD`/`RMDIR`,
`DEL`/`ERASE`, `REN`/`RENAME`, `TYPE`, `MORE`, `CLS`, `PATH`, `ASSOC`,
`FTYPE`, `SET`, `SETLOCAL`, `ENDLOCAL`, `IF`, `FOR`, `GOTO`, `CALL`,
`SHIFT`, `EXIT`, `PAUSE`, `REM`, `VERIFY`, `CMD`, `START`, `PROMPT`, `TITLE`,
`COLOR`, `DOSKEY`, `HELP`, `PUSHD`, `POPD`, `SUBST`, `DATE`, `TIME`, `VER`,
`VOL`, `LABEL`, `BREAK` and `CHCP`. Track `SET /A`, `SET /P`, `@` and
`ELSE` as command options or interpreter syntax rather than assuming they are
independent command files. This is a research queue, not a claim that every
item is built in or already implemented; follow the
[implementation order](README.md#implementation-order).

Research sources include the [historical DOS index](https://www.easydos.com/dosindex.html)
and the [modern Windows commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands).
Neither source alone establishes the target inventory. See the
[documentation gate](05-command-documentation.md).
