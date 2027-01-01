# GOTO

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented. The Windows 95 help screen has been observed; remaining
label-resolution behavior needs direct tests.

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

## Implemented subset

- Finds the first case-insensitive whole label name, including indented labels.
- `GOTO :EOF` leaves the running batch and preserves error level.
- A missing label reports the measured message, sets level 1 and ends the
  batch; outside a batch a named target is silent and an omitted target sets 1.
- `GOTO /?` and `HELP GOTO` use the shared help page and do not request a jump.

## Still open

- Trailing words after a valid label are ignored. Outside a batch, a missing
  target is silent and sets 1. Omitted/colon-only behavior inside batch remains
  blocked pending direct evidence.
- Duplicate labels select the first whole-name match, and backwards jumps are
  supported; bounded regressions cover a terminating backwards loop.
- Consolidated tests for `GOTO` outside batch files and exact stream behavior.

**Acceptance:** Bounded tests cover forward and backward jumps, labels that
are absent or duplicated, casing, loop termination and malformed input.
`GOTO /?` and `HELP GOTO` are byte-identical and leave the session running.

## Observed on Windows 11 (10.0.26200.10251)

An indented label (blanks before the colon) is found. A missing label prints
`The system cannot find the batch label specified - NAME`, sets level 1 and
ends the batch file. Labels count in full (names differing after the eighth
character are different). `goto` outside a batch file is silent; without a
label it sets level 1. Details in spec 07/04.
