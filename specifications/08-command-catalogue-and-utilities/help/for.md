# FOR

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented. The Windows 95 help screen has been observed; remaining
semantics still need behavioral verification.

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

Implementation currently covers the command-line form `FOR %x IN (literal
set) DO command`. The single-letter variable is case-sensitive, the set splits
on blanks, commas and semicolons, and the command can contain `%x`. In batch
files, `%%x` is expanded to the same case-sensitive loop variable. Wildcard
expansion, modifiers, parenthesised bodies, nested loops and other `/F` options
remain unsupported. `/D` expands one existing directory path's
case-insensitive `*`/`?` filename pattern, keeps only directories, and preserves
the typed parent path. The rest of the command line after
`DO`, including `&` sequences, belongs to each iteration. `FOR /L %x IN
(start,step,end) DO command` expands a decimal integer range with a nonzero
positive or negative step and runs no iterations when start is already outside
the indicated direction. `FOR /R root %x IN (pattern) DO command` walks one
existing root without following symlinks, returns matching files as absolute
Windows paths and uses one case-insensitive `*`/`?` pattern.
`FOR /F "tokens=... delims=..." %x IN (file) DO command` currently supports
one UTF-8 file, comma-separated positive token indexes and ascending ranges
such as `tokens=1-3,5`, `tokens=*`, an explicit delimiter set, `skip=n`, and a
one-byte `eol=` character. Empty lines are skipped; the line is ignored when
its first byte is the configured EOL character after `skip` has counted
physical lines. `usebackq` permits one quoted file name with spaces; backquote
command and string sources are not implemented. A missing input file reports
`The system cannot find the file NAME.` and sets error level 2.
Single-quoted command sets are implemented by running the enclosed text in a
child Bat interpreter and tokenizing its standard output. The child receives
the session environment and the current directory.

Runtime `FOR /?` uses command-owned text in `interpreter/for.rs`; `HELP FOR`
and `HELP.EXE FOR` produce the same bytes. The text explains every accepted
parameter (`%x`/`%%x`, set, command, root, start/step/end, `tokens`, `delims`,
`skip`, `eol`, `usebackq`) and labels unsupported variants.

## Still open

- Remaining variable modifiers for attributes, short names, timestamps, size
  and PATH search (`a`, `s`, `t`, `z`, `$PATH`) remain open.
- Nested and parenthesised bodies are implemented; multiline continuation edge
  cases remain to verify separately.
- `/D` multiple patterns and additional path rules.
- `/R` default/empty roots, multiple patterns, directories and modifiers.
- `/F` multiple
  files and option combinations not already listed.
- Batch `%%i` beyond the basic literal/compound-body test.
- Echo-on display of each expanded FOR command.
- Reference fixtures for every supported form and invalid syntax.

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
