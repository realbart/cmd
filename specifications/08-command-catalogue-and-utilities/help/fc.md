# FC

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help lists the options below.

Compare files as text or binary data and report differences.

| Option | DOS-era research lead |
|---|---|
| `/A` | Abbreviate text differences. |
| `/B`, `/L` | Select binary or text comparison. |
| `/C` | Ignore case for text comparison. |
| `/LBn` | Set the text comparison line-buffer limit. |
| `/N` | Include line numbers. |
| `/T`, `/W` | Control tab handling and whitespace comparison. |
| `/n` | Configure the number of matching lines needed to resynchronize. |

Default mode depends on file type according to the sources; verify the
Windows 95 extension list, wildcard pairing, output and status codes.
Modern `/U` and `/OFFLINE` are not established by the historical observation.

Sources: [DOS-era FC](https://www.easydos.com/fc.html),
[modern FC](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fc),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests include identical and differing files, binary
bytes, text resynchronization, buffer boundaries, wildcards and missing files.
