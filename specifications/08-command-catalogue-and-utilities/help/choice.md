# CHOICE

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. The Windows 95 help screen lists `/C`, `/N`, `/S` and `/T`;
their actual input and status behavior needs testing.

Prompt for one key from a specified set. The DOS-era reference describes:

| Option | DOS-era research lead |
|---|---|
| `/C` | Supply the allowed keys. |
| `/N` | Suppress display of the choice list. |
| `/S` | Distinguish uppercase and lowercase keys. |
| `/T` | Select a default key after a timeout; the historical syntax combines the key and seconds with a comma. |

The DOS-era source describes a 0–99 second range; verify it on Windows 95.
Modern Windows documents different switches and timeout syntax, including
`/CS` and `/D`; do not silently substitute that grammar.

Sources: [DOS-era CHOICE](https://www.easydos.com/choice.html),
[modern CHOICE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/choice),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** In a timeout-bounded PTY test, send valid and invalid keys,
test the case-sensitive setting, default timeout, redirected input and
interruption. Compare returned `ERRORLEVEL` and output with Windows 95.

## Observed on Windows 11 (10.0.26200.10251)

`echo y| choice /c yn /m Question` printed `Question [Y,N]?Y` and returned
error level 1 (the position of the chosen key in the list). Recorded with
`tests/windows/open-questions-2.cmd` (group 6).
