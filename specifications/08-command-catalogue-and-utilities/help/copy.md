# COPY

**Status:** Modern Windows CMD reference draft; not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/copy)

**Windows 95 observation:** On 2026-12-28, `COPY /?` was observed in the
[PCjs Windows 95 4.00.950 machine](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/)
in DOS mode. Its displayed help includes `/A`, `/B`, `/V`, `/Y` and `/-Y`,
and describes `COPYCMD` and concatenation. It does not list the modern
`/D`, `/N` or `/Z` switches. This is a help-screen observation, not a
behavioral test or proof that unlisted options are rejected.

Copy files, or join input files into one output.

```text
COPY [options] source [options] [+ source [options] ...] [destination [options]]
```

`source` identifies input files, possibly using wildcards. `destination` may
name a file or directory; when omitted, the current directory is normally
used. When joining files with `+` and omitting the destination, the first
file is the target. An ordinary copy onto itself fails. Paths containing
spaces need appropriate quoting.

| Option | Modern Windows reference meaning |
|---|---|
| `/A` | Text mode: on input, stop at byte `1A` hexadecimal; on output, add an end-of-file marker. Placement affects which operand uses this mode. |
| `/B` | Binary mode: copy the entire input, including `1A`; do not append an end-of-file marker to output. |
| `/D` | Permit encrypted inputs to be saved decrypted. |
| `/V` | Request verification of written data. |
| `/N` | Use an available short name when applicable. |
| `/Y` | Suppress overwrite confirmation. |
| `/-Y` | Request overwrite confirmation. |
| `/Z` | Use restartable network copying and display progress. |
| `/?` | Show command help. |

Normal copying defaults to binary mode; combining files defaults to text
mode. `/A` and `/B` may affect subsequent operands and interact with
per-source or destination placement: validate the precise grammar on the
reference. Overwrite prompting depends on `/Y`, `/-Y`, `COPYCMD`, and
whether the command runs from a batch file. Device operands and wildcard
combinations have additional behavior. The Microsoft page describes
timestamp refresh with `COPY /B source +,,`; test before adopting it.

```text
COPY notes.txt archive\notes.txt
COPY /B part1.bin + part2.bin whole.bin
COPY /Y *.log archive\
```

## Compatibility and tests

The documented options and defaults above are not proof of DOS 6.22 support.
The host may lack encrypted files, short names, restartable remote copying,
or Windows device semantics; fail explicitly where the selected feature is
unavailable. The reference page says zero-byte files need `XCOPY`, which
requires verification against the pinned Windows version before enforcing it.
Verify omitted destinations, binary and text `1A` handling, option placement,
wildcards, joining, overwrite policies, existing/self targets, redirection,
errors, partial writes and status against each profile with bounded timeouts.
