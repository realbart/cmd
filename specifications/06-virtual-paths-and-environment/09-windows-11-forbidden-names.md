# Observed on Windows 11: names with forbidden characters

Recorded with `tests/windows/forbidden-names.cmd` and `forbidden-names.ps1` on
Windows 11 (10.0.26200.10251, code page 437, NTFS). WSL could not be installed
(no virtualization in the VM), so the names were made directly: the private
use code points U+F001, U+F022 (`"`), U+F02A (`*`), U+F03A (`:`), U+F03C (`<`),
U+F03E (`>`), U+F03F (`?`), U+F05C (`\`) and U+F07C (`|`) in `p<c>q.txt`, and
through the `\\?\` prefix the names `trail.`, `trailsp ` (trailing blank),
`con`, `aux.txt`, `nul` and `com1.txt`. Whether WSL picks exactly these code
points is not measured here.

## Private use characters (WSL-style replacement)

- They are ordinary characters for the file system. `dir` lists them, with the
  normal size and date columns. In code page 437 output each one is shown as
  `?`: `dir /b` redirected to a file holds the byte `3F`, so the original name
  cannot be recovered from cmd output, and nine different files all print as
  `p?q.txt`.
- Wildcards work on them: `p?q.txt` matches all nine (one character), `p*.txt`
  matches all nine plus `plain.txt`, `del p*q.txt` removes them (level 0).
- Inside a batch file `for %f in (*)` hands the real Unicode name to the loop
  variable, and built-ins that use it work: `if exist "%~1"`, `type`, `copy`
  (all level 0), including after the name was passed through `call :label
  "%%f"`.
- An external program that receives the name through the ANSI/OEM command line
  loses the character: `findstr /m content "p?q.txt"` printed `FINDSTR: Cannot
  open p?q.txt` (nine times, as `?` matched every file) and returned 1.

## Names Win32 refuses

- **Trailing dot or blank** (`trail.`, `trailsp `): `dir` lists them, but
  `if exist` is false, `type` prints `The system cannot find the file
  specified.` (level 1), `copy` fails (1), `findstr` cannot open them, and
  `dir /b trail.` gives `File Not Found` (1). The trailing character is removed
  from names given to Win32: `echo x> trail.` created a file `trail`, and
  `echo x> "trailsp "` created `trailsp`; `mkdir "dir."` created `dir`
  (level 0). `del trail.` removed the file `trail`, not `trail.`; `trail.` and
  `trailsp ` could only be removed with the `\\?\` prefix.
- **Device names** (`con`, `nul`): `dir` lists the files and `exist` is false.
  `type con` reads the console and does not end (the first run hung; use
  `< nul`). `dir /b con` and `dir /b nul` give `File Not Found` (1).
  `mkdir con` prints `The directory name is invalid.` (1). `del con` prints
  `The filename, directory name, or volume label syntax is incorrect.` and
  level **123**. `echo x> con` writes to the console.
- **`aux.txt` and `com1.txt`**: ordinary files. `exist`, `type`, `copy`,
  `findstr`, `del` and `echo x> aux.txt` work normally. Only the exact device
  names (`con`, `nul`, probably also `aux`, `prn`, `com1` without extension)
  are special.

## Creating a name with a forbidden character

All of these failed with error level 1 and no file was created:

| Command | Message |
|---|---|
| `echo x> "a:b.txt"` | `The system cannot find the path specified.` (read as drive `a:`) |
| `echo x> "a*b.txt"` | `The filename, directory name, or volume label syntax is incorrect.` |
| `echo x> "a?b.txt"` | `The filename, directory name, or volume label syntax is incorrect.` |
| `mkdir "a:b"` | `The system cannot find the drive specified.` |

`echo` does not change the error level, so the level printed after a failed
`echo x> name` is the level left by the command before it.

## Consequences for bat on Linux

- A Linux name containing `: * ? < > | " \` or control characters has no
  faithful Windows spelling. Windows itself (via WSL) maps such characters to
  private use code points; cmd then lists the name but only a few commands
  reach it, and the name prints as `?` in cp437.
- Trailing dots and blanks, and the exact device names, are treated by Win32
  as different names than the ones stored; a Linux file `trail.` would not be
  reachable by `type`. bat has to decide whether to follow this or to keep the
  exact Linux name (an open decision, see
  [filesystem compatibility](04-filesystem-compatibility.md)).
- Not measured: the actual WSL mapping, and the Linux view of these files.

## Design: names with forbidden characters in the POSIX profile

Decided in discussion; not yet implemented or tested.

- A name that contains a character Windows forbids (`: * ? < > | " \`) must be
  quoted, just like a name with spaces.
- Ambiguity between drive `c:` and a file named `c:` is removed by an explicit
  path: `.\c:`.
- Escapes work only inside quotes, with `|` as escape character. `|` cannot occur
  in a valid Windows name, so no existing script changes meaning.

  | Written | Meaning |
  |---|---|
  | `\|*` | literal `*` |
  | `\|?` | literal `?` |
  | `\|\` | literal `\` |
  | `\|"` | literal `"` |
  | `\|\|` | literal `\|` |

- A literal quote may also be written doubled (`""`), as in the CRT argument
  rules. Both forms are accepted for usability.
- Quotes do not suppress wildcards (Windows compatibility: `dir "C:\Program
  Files\*.exe"` must keep working). An unescaped `*` or `?` inside quotes stays
  a wildcard.
- Quote counting: a pre-pass scans the line left to right while tracking
  whether it is inside quotes. Inside quotes it consumes `||` first, and then
  rewrites `|"` to `""`. A doubled quote toggles the quote state twice, so the
  existing cmd quote counting stays correct and `&`, `|`, `<`, `>` stay
  protected inside quotes. Outside quotes `|` remains the pipe operator.
  Example: `"a||"` is a literal `|` followed by a closing quote, not `|"`.
  The other escapes (`|*`, `|?`, `|\`) are resolved after splitting, when the
  name is interpreted. This pre-pass is a proposal and has not been tested.
- Rejected alternatives: `[*]` (`[` and `]` are valid in names), `^` (eaten by
  cmd), `**` (a valid pattern equal to `*`; `??` is common so `?` cannot be
  doubled), `/` (path separator; `"sub/*.txt"` and `/?` occur in scripts).
- Open: strict profile spelling (PUA characters), and `trail.`/`trailsp `
  handling (see above).
