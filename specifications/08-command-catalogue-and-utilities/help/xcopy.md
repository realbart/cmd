# XCOPY

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help lists `/A`, `/M`, `/D`, `/P`, `/S`, `/E`,
`/V` and `/W`. Test semantics and availability of additional switches.

Copy files and directory trees, with optional selection and prompting.

| Option | DOS-era research lead |
|---|---|
| `/A`, `/M` | Select archive-marked files; `/M` also changes an archive attribute. Which file's attribute changes requires reference verification. |
| `/D` | Select files according to a date. |
| `/P`, `/W` | Prompt per file, or wait before beginning. |
| `/S`, `/E` | Include subdirectories; `/E` includes empty ones in combination with `/S`. |
| `/V` | Request verification. |

Omitted destinations, ambiguous file-versus-directory targets, overwrite
confirmation, wildcards, zero-length files and status codes need Windows 95
tests. The DOS-era and modern sources differ in their description of `/M`:
do not resolve the discrepancy without an experiment. Modern features such
as `/J`, `/B` and `/COMPRESS` are not established by this help observation.

Sources: [DOS-era XCOPY](https://www.easydos.com/xcopy.html),
[modern XCOPY](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/xcopy),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Use disposable trees and bounded tests for recursion, empty
directories and files, attributes, date boundaries, prompting, interruption,
read/write failures and status codes.
