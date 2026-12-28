# GOTO

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. The Windows 95 help screen has been observed, but label
resolution behavior needs direct tests.

Continue a batch file at a named label.

```text
GOTO label
```

Research label matching, duplicate and missing labels, case, search
direction and interaction with batch context. Modern CMD documents a special
`:EOF` target; do not assume Windows 95 supports that extension.

Sources: [DOS-era GOTO](https://www.easydos.com/goto.html),
[modern GOTO](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/goto),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests cover forward and backward jumps, labels that
are absent or duplicated, casing, loop termination and malformed input.
