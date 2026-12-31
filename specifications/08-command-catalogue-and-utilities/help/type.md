# TYPE

**Priority:** DOS 6.22 internal command; default target: modern Windows.
**Status:** Initial subset.

Write the bytes of one file to standard output.

```text
TYPE [drive:][path]file
```

## Implemented

- Resolves one quoted or unquoted virtual path with the same drive and
  case-insensitive lookup rules as other internal file operations.
- Copies a regular file byte-for-byte to standard output without adding a
  newline or interpreting the content.
- `TYPE /?` and `HELP TYPE` use the shared help page.
- A missing operand prints `The syntax of the command is incorrect.` to
  standard error and sets status 1.
- A missing file, directory or unrepresentable path reports a command error and
  sets status 1. A successful copy sets status 0.

## Still open

- More than one input file.
- Wildcard arguments and DOS devices.
- Exact compatibility for special files, read failures, partial output and
  multiple-input continuation.
- Code-page conversion; the initial implementation is deliberately byte based.

**Acceptance:** A bounded test copies binary data without changing bytes,
quotes paths containing spaces, checks exact status for missing operands and
files, verifies no newline is added, and requires byte-identical direct and
external help.
