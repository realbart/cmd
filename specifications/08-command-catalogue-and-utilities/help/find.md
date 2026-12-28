# FIND

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help lists `/V`, `/C`, `/N` and `/I`.

Search text input for a literal string and display matching lines. The
DOS-era reference describes a quoted search string.

| Option | DOS-era research lead |
|---|---|
| `/V` | Select lines without the string. |
| `/C` | Output a count instead of matching lines. |
| `/N` | Include line numbers. |
| `/I` | Ignore letter case. |

The DOS-era and modern sources differ on filename wildcards; verify Windows
95 behavior rather than choosing either claim. Also test standard input,
quotation marks, encodings, line endings and status values.

Sources: [DOS-era FIND](https://www.easydos.com/find.html),
[modern FIND](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/find),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests cover all listed options and combinations,
multiple inputs, missing files, literal punctuation, no match and pipe EOF.
