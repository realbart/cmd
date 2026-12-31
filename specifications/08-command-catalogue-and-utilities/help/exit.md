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

## Still open

- Overflow, malformed numeric values and exact syntax messages.
- `/B` outside a batch file and quoted/trailing forms.
- Consolidated interactive, batch and call-stack tests.

Runtime `EXIT /?` uses the shared help renderer and does not end the session.
`HELP EXIT` and `HELP.EXE EXIT` produce the same bytes.
