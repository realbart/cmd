# Pin and inventory the historical baseline

**Result:** Select a specific legally obtained Windows 95/MS-DOS 7 release,
locale, installed components and reference environment. Inventory its
`COMMAND.COM` internal commands and shipped external utilities, including
extension, aliases, optional components, help source and relevant profile.
Distinguish command-prompt commands from boot-time `CONFIG.SYS` directives.
Compare the candidate list to the reference and document discrepancies.

First research and prioritize the MS-DOS 6.22 subset represented by the
[PCjs listings](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/):
distribution disks, supplemental disk and separately listed boot disk. The
listings include compressed installer files, drivers, configuration and data,
not just commands; distinguish these and verify installed executable names.
The listings alone do not enumerate internal commands in `COMMAND.COM`.
Use Windows 95 behavior, not DOS 6.22 behavior, as the initial feature
target for those commands. Keep DOS 6.22 evidence separate from DOS 7
evidence; if a 6.22 command is not found on the chosen Windows 95
installation, research optional components and ask how to handle it.
See the [extension-filtered executable inventory](dos-622-executable-inventory.md)
for disk provenance and exact-name Microsoft reference links.

**Acceptance:** Each installed reference command is represented with a
source, classification, target status and test plan; inventory gaps and
missing reference evidence are visible. No command is labeled DOS 7 solely
because it occurs in a current Windows reference or a DOS 6-era index.
