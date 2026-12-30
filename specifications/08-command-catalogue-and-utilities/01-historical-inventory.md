# Pin and inventory the historical baseline

**Result:** Select a specific Windows 95/MS-DOS 7 release and document its
locale and components where established by version-appropriate sources.
Inventory its `COMMAND.COM` internal commands and shipped external
utilities, including extension, aliases, optional components, help source
and relevant profile. Distinguish command-prompt commands from boot-time
`CONFIG.SYS` directives. Compare candidate entries with documentation and
record discrepancies and unknowns. A reference environment is not required
for this phase.

First research and prioritize the MS-DOS 6.22 subset represented by the
[PCjs listings](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/):
distribution disks, supplemental disk and separately listed boot disk. The
listings include compressed installer files, drivers, configuration and data,
not just commands; distinguish these and verify installed executable names.
The listings alone do not enumerate internal commands in `COMMAND.COM`.
Inventory each command's DOS 6.22 arguments, flags and basic behavior as
well as the command itself. Within the active command scope, those DOS-present items have implementation
priority over later-only flags and commands. Windows 95 additions form the
next priority tier. Where applicable, use current Microsoft-documented
Windows behavior for the selected items. Keep DOS 6.22, DOS 7 and modern
Windows evidence separate; if a DOS command is absent from modern
documentation, record it as a separately researched legacy item.
The [scope order](README.md#implementation-order) prioritizes internal commands
before broad external work, with an optional single proof-of-concept exception.
See the [extension-filtered executable inventory](dos-622-executable-inventory.md)
for disk provenance and exact-name Microsoft reference links.

**Acceptance:** Each documented candidate is represented with its source,
classification, target status and test plan; its DOS 6.22 arguments and
flags are identified with evidence or marked unknown. Inventory gaps and
uncertain installed components are visible. No command is labeled DOS 7
solely because it occurs in a current Windows reference or a DOS 6-era index.
