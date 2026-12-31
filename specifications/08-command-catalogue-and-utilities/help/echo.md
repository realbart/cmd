# ECHO

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented.

Display text, or show and change command echo.

```text
ECHO [ON | OFF | text]
ECHO.
```

## Implemented

- `ECHO text` writes the text and newline to the current output.
- `ECHO ON` and `ECHO OFF` change whether batch commands are displayed.
- `ECHO` alone prints `ECHO is on.` or `ECHO is off.`.
- Separatorless and punctuation forms implemented by the parser print the
  remaining text without reformatting.
- Successful ECHO preserves the previous error level.

## Still open

- A consolidated separator/blank/ punctuation behavior table.
- Exact trailing-space preservation for every operator boundary.
- Reference fixture for `ECHO`, `ECHO ON/OFF` and `ECHO.`

Runtime `ECHO /?` uses the shared help renderer. `HELP ECHO` and `HELP.EXE ECHO`
produce the same bytes.

Sources: Windows 11 observations in
`specifications/07-command-interpreter-and-batch/11-windows-11-observations-round-2.md`.
