# SHIFT

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented. The Windows 95 help screen has been observed.

Advance the positional arguments visible to a batch file, allowing later
arguments to be processed.

```text
SHIFT
```

The DOS-era reference describes successive shifts bringing later arguments
into the visible `%1` through `%9` positions. Test `%0`, exhausted arguments,
and scope across nested calls. Modern CMD documents `SHIFT /n` as an
extension; it is not automatically part of the Windows 95 profile.

Sources: [DOS-era SHIFT](https://www.easydos.com/shift.html),
[modern SHIFT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/shift),
[Windows 95 observations](../windows-95-reference-observations.md).

## Implemented subset

- Plain `SHIFT` removes `%0` and moves later parameters down.
- `SHIFT /0` through `/9` is parsed and shifts from that position.
- Plain `SHIFT` outside a batch is accepted.
- Any other non-empty argument produces `Invalid parameter to SHIFT command`,
  sets level 1, and leaves all batch parameters unchanged. The previous error
  level is preserved by a valid shift.
- `SHIFT /?` and `HELP SHIFT` use the shared help page and do not modify batch
  parameters.

## Still open

- Exhausted SHIFT is a no-op and preserves `%*`. Nested CALL label frames use
  independent argument storage. `/0`/`/2`/`/9`, `%0`, `%2` and `%*` stability
  are covered.

**Acceptance:** A bounded batch test checks repeated shifts, more than nine
arguments, missing arguments and independent nested-call argument state.
Invalid options report the specified message and status without shifting.
`SHIFT /?` and `HELP SHIFT` are byte-identical and leave parameters unchanged.

## Observed on Windows 11 (10.0.26200.10251)

`shift /x` (unknown option) prints `Invalid parameter to SHIFT command`, sets
level 1 and shifts nothing; a plain `shift` outside a batch file is accepted
silently. `shift` keeps the error level. Details in spec 07/04.
