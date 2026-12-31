# REM

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented.

Treat the remainder of a command line as a comment.

```text
REM text
```

## Implemented

- `REM` and `@REM` consume through the physical line, including operators and
  carets.
- `REM` directly followed by `&` is a remark.
- REM preserves the prior error level.
- `REM /?` and `HELP REM` use the shared help page and otherwise leave command
  execution unchanged.

## Still open

- Exact behavior of `rem|`, `rem<`, `rem>` without a delimiter.
- More stream/echo display and batch-continuation tests.

**Help acceptance:** `REM /?` and `HELP REM` are byte-identical. Help detection
applies only to the complete `/?` argument; ordinary remark text remains
consumed as a comment and does not affect error level.
