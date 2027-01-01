# XCOPY

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Initial external-module subset. Windows 95 help lists `/A`, `/M`, `/D`, `/P`,
`/S`, `/E`, `/V` and `/W`. Test semantics and availability of additional switches.

Copy files and directory trees, with optional selection and prompting.

```text
XCOPY source [target] [/S] [/E] [/V] [/Y | /-Y] [/Q] [/C] [/I] [/F] [/L] [/H] [/T] [/P] [/W]
```

## Implemented

- `/S` copies subdirectory contents recursively.
- `/E` creates empty directories and enables recursive traversal.
- `/Y` accepts non-interactive overwrite policy.
- `/Q` suppresses per-file output but still prints the copied-file summary.
- `/V` verifies each destination through the shared COPY primitive.
- `/C` continues after per-file copy failures, reports a nonzero final status,
  and includes only successful copies in the summary.
- `/I` explicitly selects directory-target semantics for the current directory
  copy policy.
- `/F` selects full source-to-target names for per-file output.
- `/L` lists the selected source-to-target names and performs no writes.
- On Linux, dot-name hidden files are skipped unless `/H` is selected. `/H`
  also permits recursive traversal into hidden directories.
- `/T` copies directory structure only. Add `/E` to retain fileless subtrees.
- `/P` asks once for each selected regular file. Only YES/Y copies it.
- `/W` waits once before copying begins.
- `/-Y` asks before replacing an existing target file. `/Y` suppresses that
  overwrite confirmation.
- One source filename wildcard selects regular entries in its virtual parent;
  the target is a directory.
- Omitted destination uses the current virtual directory.
- With `/I`, an explicit regular-file source is copied as its basename into
  the target directory. Without `/I`, that destination ambiguity remains
  unsupported.
- The command runs as a trusted external `.exe` module and uses host
  filesystem enumeration, directory creation, copy and stdout services.

## Still open

- `/A`, `/M`, `/D`, `/J`, `/B`,
  `/COMPRESS`, prompting, timestamps/attributes and exclusion lists.
- Exact collision, partial failure, source-is-file and destination ambiguity.
- Integration into external `HELP XCOPY`.

| Option | DOS-era research lead |
|---|---|
| `/A`, `/M` | Select archive-marked files; `/M` also changes an archive attribute. Which file's attribute changes requires reference verification. |
| `/D` | Select files according to a date. |
| `/P`, `/W` | Prompt per file, or wait before beginning. |
| `/S`, `/E` | Include subdirectories; `/E` includes empty ones in combination with `/S`. |
| `/V` | Request verification. |

Ambiguous file-versus-directory targets, overwrite
confirmation, wildcards, zero-length files and status codes need Windows 95
tests. The DOS-era and modern sources differ in their description of `/M`:
do not resolve the discrepancy without an experiment. Modern features such
as `/J`, `/B` and `/COMPRESS` are not established by this help observation.

## Shared filesystem architecture

XCOPY must not override the product filesystem layer or implement another
native-path/mount model.

- Enumerate every source directory through the shared virtual-filesystem
  service so mount exclusions, visibility, case collisions and metadata remain
  identical to DIR and COPY.
- Own XCOPY policy in the command module: recursive traversal, destination
  directory creation, selection by archive/date, prompt/wait behavior,
  overwrite policy, empty directories and totals.
- Reuse the existing COPY primitive for each selected regular file. A file
  copy must not be independently reimplemented in the XCOPY traversal.
- Future optimized copying (for example reflink or copy range) is implemented
  below the shared copy primitive and therefore applies consistently to COPY
  and XCOPY.
- A failure reports which selected path failed and updates XCOPY status/summary
  according to the chosen reference profile; it must not silently switch to a
  native host `cp` or `xcopy` executable.

Sources: [DOS-era XCOPY](https://www.easydos.com/xcopy.html),
[modern XCOPY](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/xcopy),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Use disposable trees and bounded tests for recursion, empty
directories and files, attributes, date boundaries, prompting, interruption,
read/write failures and status codes.
