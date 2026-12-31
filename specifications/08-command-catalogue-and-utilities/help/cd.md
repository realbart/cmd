# CD / CHDIR

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented.

Show or change the current directory of a DOS drive.

```text
CD [/D] [path]
CHDIR [/D] [path]
C:
```

## Implemented

- `CD` and `CHDIR` show the current directory when used without a path.
- `CD path` changes the current drive's directory.
- `CD /D path` changes the directory and current drive.
- `C:` switches to drive C's remembered directory.
- Successful CD resets error level to 0.

## Still open

- Invalid drive/path messages and exact stream behavior.
- Remembered-directory tests for every drive and `/D` transition.
- Compatibility of an unquoted path containing blanks and `CD d ..`.
- Help must reflect only the path/drive behavior implemented above.

Runtime `CD /?` and `CHDIR /?` use the shared help renderer. `HELP CD`,
`HELP CHDIR` and their explicit `.EXE` forms produce the same bytes.
