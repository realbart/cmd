# Major step 8: command catalogue and utilities

Use the Microsoft Windows Commands catalogue as the ultimate functional
target, without claiming an unverified list is complete or confusing modern
Windows commands with historical ones. The
[research policy](../05-compatibility-and-sources.md) requires
version-specific documentation, tests and original summaries.

## Implementation order

1. Establish the required interpreter, filesystem and other shared foundations.
   Prioritize the full modern `cmd.exe` startup parameter inventory and
   meaningful `bat` equivalents early, including modern options outside the
   normal historical tiers; see [CLI](../07-command-interpreter-and-batch/01-cli-and-nested-cmd.md#early-startup-parameter-milestone).
2. Optionally implement at most one external command as an end-to-end proof of
   concept once its prerequisites are ready. `WHERE`, `DOSKEY` and `TREE`
   are examples, not a choice. A working interpreter alone is not proof of
   external `cmd.exe` file/module dispatch. Do not invent a selection or
   make the optional proof a blocker for internal commands.
   Current selection for the prototype: `HELP`, because it exercises resolution,
   loading, ABI, arguments and a host service callback without first requiring
   recursive traversal or terminal editing.
3. Prioritize internal commands as fully as practical. Start with commonly used
   `ECHO`, `CD`, `DIR`, `COPY` and `MOVE` when eligible; preserve dependencies
   and historical tiers. Implement individual behaviors and flags, not a
   misleading claim of completeness based on basic command dispatch.
   `MKLINK` is a user-promoted file-related built-in priority, but its link
   metadata prerequisite must be complete before creation is accepted.
4. After the internal-command milestone, report remaining blocked items and ask
   the user to decide whether external commands belong in separate projects
   before expanding the external catalogue. This is an organization decision,
   not an automatic change to the command-file and module contract.

Within the active command scope, prioritize the MS-DOS 6.22 subset indicated by the
[PCjs distribution and boot disk listings](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/),
plus its interpreter's internal commands. Within these commands, implement
the arguments, flags and basic behaviors also present in MS-DOS 6.22 first,
using current Microsoft-documented behavior where applicable. Next prioritize
additional Windows 95 commands and flags, then remaining modern Windows
features. This prioritization does not remove the broader compatibility
goals or establish that every DOS 6.22 utility was installed in Windows 95.

## Testable steps

- [Pin and inventory the historical baseline](01-historical-inventory.md)
- [Internal command families](02-internal-commands.md)
- [External command families](03-external-commands.md)
- [Modern CMD extensions](04-modern-extensions.md)
- [Command documentation and help](05-command-documentation.md)
- [DOS command files and host invocation](06-host-invocable-files.md)
- [Hardware and destructive operations](07-platform-dependent-commands.md)
- [Microsoft command-list assessment](08-microsoft-command-list.md)
- [Open Windows-to-host compatibility decisions](09-open-compatibility-decisions.md)
- [Native command files and misuse diagnostics](11-native-prefixed-modules.md)
- [TASKLIST and host process visibility](12-tasklist-process-visibility.md)
- [Unattended command and flag workflow](13-command-flag-workflow.md)

The [managed command design](10-managed-command-files.md) is historical
research, not an implementation step; the implementation is Rust.

The [candidate catalogue](command-catalogue.md) records initial research
leads; it is not a verified Windows 95 installation manifest.
The [DOS 6.22 executable inventory](dos-622-executable-inventory.md)
records every requested file-extension match in the PCjs disk listings and
links exact-name entries in the Microsoft index.
Original [command help drafts](help/README.md) can be written in advance.
See the [Windows 95 reference observations](windows-95-reference-observations.md)
for the commands examined so far.
