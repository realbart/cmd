# FOR

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. The Windows 95 help screen has been observed; semantics
still need behavioral verification.

Repeat a command for entries in a set. The DOS-era reference distinguishes a
single `%` in an interactive command from `%%` inside a batch file.

```text
FOR %x IN (set) DO command
FOR %%x IN (set) DO command
```

Sets can include filename patterns. Check literal entries, empty matches,
wildcard expansion, variable case, quoting and nested loops against the
selected Windows 95 reference. Modern CMD's `/D`, `/R`, `/L`, `/F` and
parameter modifiers are separate extensions, not assumed Windows 95 behavior.

Sources: [DOS-era FOR](https://www.easydos.com/for.html),
[modern FOR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/for),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests cover prompt and batch forms, literal and
wildcard sets, substitution, no matches, syntax errors and loop control.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 4); commands ran at
the command line (echo on) in a directory `P`. For a batch file with
`@echo off` only the output lines apply.

- With echo on, every iteration prints an empty line, then `P>command  `
  (the expanded command with two trailing blanks) and then its output. A nested
  FOR prints the inner `for` line once per outer iteration, with the outer
  variable already substituted.
- The set separates on blanks, commas and semicolons: `(a,b;c d)` gives four
  items. An empty set and a pattern without matches run nothing, level 0.
- `d\*.txt` gives `d\a.txt`, `d\b.txt` (as written, sorted); `%~nxi` gives
  `a.txt`. `/d %i in (d\*)` lists directories only (`d\sub`). `/r d` gives full
  paths. `/l` counts up and down (`(3,-1,1)`), and `(1,1,0)` runs nothing.
- `/f`: default delimiters are blank and tab and the default token is the
  first; `"tokens=1,2 delims=,"`, `"tokens=*"` (skips leading blanks, keeps the
  rest), `"tokens=2,3"`, `"tokens=1-3"`, `"skip=1"` and `"usebackq"` with a
  quoted file name behave as documented. A set in single quotes runs a command
  (`'echo hello world'` with `delims=`). Empty lines are skipped; lines
  starting with `;` are skipped (default `eol=;`); `eol=b` makes `;` an
  ordinary character and skips lines starting with `b`.
- `/f` on a missing file prints `The system cannot find the file nope.txt.`
  with error level 2.
- Variables are case sensitive: `%i` and `%I` differ (a `%I` in the body that
  is not the loop variable is printed as typed).
- `for %i in (a b) do echo %i& echo z` runs both commands per iteration
  (`a`, `z `, `b`, `z `): the `&` belongs to the body.
- `for %i in (a b)` and `... do` without a command print `The syntax of the
  command is incorrect.`, level 1.
