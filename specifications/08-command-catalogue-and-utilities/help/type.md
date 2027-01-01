# TYPE

**Priority:** DOS 6.22 internal command; default target: modern Windows.
**Status:** Initial subset.

Write the bytes of one or more files to standard output.

```text
TYPE [drive:][path]file [...]
```

## Implemented

- Resolves quoted or unquoted virtual paths with the same drive and
  case-insensitive lookup rules as other internal file operations.
- Copies regular files byte-for-byte in argument order without adding a
  separator, newline or interpreting the content.
- `TYPE /?` and `HELP TYPE` use the shared help page.
- A missing operand prints `The syntax of the command is incorrect.` to
  standard error and sets status 1.
- A missing file, directory or unrepresentable path reports a command error and
  sets status 1. A successful copy sets status 0.

## Still open

- DOS devices and wildcard patterns spanning more than one argument.
- One `*`/`?` filename pattern per operand is implemented.
- Exact compatibility for special files, read failures, partial output and
  multiple-input continuation.
- A later missing operand stops processing: bytes from earlier operands are
  already written and no later operand is attempted.
- Code-page conversion; the initial implementation is deliberately byte based.

**Acceptance:** A bounded test copies binary data without changing bytes,
quotes paths containing spaces, checks exact status for missing operands and
files, verifies no newline is added, and requires byte-identical direct and
external help.
