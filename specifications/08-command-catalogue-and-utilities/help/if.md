# IF

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. The Windows 95 help screen has been observed; behavior is
not yet independently verified.

Conditionally execute a command. DOS-era forms test file existence, string
equality or the current error level; `NOT` reverses a test.

```text
IF [NOT] EXIST name command
IF [NOT] text1==text2 command
IF [NOT] ERRORLEVEL number command
```

The modern reference defines `ERRORLEVEL n` as at least `n`, rather than
exactly `n`. Verify this and string case, quoting, missing operands and
parsing against modern Windows; use Windows 95 to establish historical
availability and differences. Modern `ELSE`, `DEFINED`, comparison
operators and `/I` must not be assumed to have existed in DOS.

Sources: [DOS-era IF](https://www.easydos.com/if.html),
[modern IF](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/if),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded batch tests cover each condition, `NOT`, true and
false branches, error-level thresholds, missing files and malformed syntax.
