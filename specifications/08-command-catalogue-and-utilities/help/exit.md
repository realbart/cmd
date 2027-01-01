# EXIT

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented.

End the interpreter, or leave the current batch file with `/B`.

```text
EXIT [/B] [status]
```

## Implemented

- `EXIT n` ends the session with status `n`.
- `EXIT` without a number keeps the current error level.
- `EXIT /B [n]` leaves one running batch file and preserves/sets the status.
- A decimal status is converted to the signed 32-bit result. Invalid text
  yields 0; an omitted value keeps the current error level. `/B` outside a
  batch follows the interpreter-ending route.

## Still open

- Quoted status text and any wider-than-64-bit decimal are invalid and produce
  0 rather than preserving the prior error level.
- Trailing forms remain open.
- Consolidated interactive, batch and call-stack tests.

Runtime `EXIT /?` uses the shared help renderer and does not end the session.
`HELP EXIT` and `HELP.EXE EXIT` produce the same bytes.
