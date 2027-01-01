# COPY

**Status:** Initial one-source, one-target binary subset; full wildcard, text
and option behavior is not implemented or validated against MS-DOS 6.22.
[Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/copy)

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

## Implemented

- `COPY source target` copies one regular file byte-for-byte.
- Quoted paths and case-insensitive virtual-path resolution are supported.
- One source filename pattern containing `*` or `?` may copy its regular-file
  matches into an existing target directory. Matches are processed in
  case-folded order.
- An existing target directory receives the source basename.
- In the non-interactive implementation, an existing regular target is
  replaced; this matches the measured Windows 11 non-interactive behavior.
- Copying onto the source path or a symlink target is refused.
- Success prints `        1 file(s) copied.` and sets status 0. Missing
  operands, source, directory source or path errors set status 1.
- `COPY /?` and `HELP COPY` share one help page.

## Still open

- `/D`, `/N`, `/-Y`, `/Z` and `COPYCMD`.
- `/-Y` asks before replacing an existing regular target. `/Y` remains the
  non-interactive overwrite policy.
- `/V` reads back the destination and verifies the intended bytes.
- `/B` selects binary copy and `/Y` permits overwrite in the current
  non-interactive subset.
- `/A` selects text copy: source bytes after the first `0x1A` are ignored and
  one `0x1A` is written at the end of the destination.
- Wildcard destinations, devices and `COPYCMD` prompt defaults. Concatenation uses
  one `+`-separated source operand; default concatenation uses `/A`, and `/B`
  keeps bytes unchanged.
- If target is omitted, copy the source into the current directory.
- Partial-write cleanup, verification, attributes and code-page/text-mode
  behavior.

**Acceptance:** Disposable tests cover binary bytes, quoted paths, overwrite,
directory targets, self-copy refusal, source preservation on errors and exact
success/error status. Wildcard copying targets a directory and prints each
matched name followed by the copied-file count. Direct and external help are
byte-identical.

The documented options and defaults above are not proof of DOS 6.22 support.
The host may lack encrypted files, short names, restartable remote copying,
or Windows device semantics; fail explicitly where the selected feature is
unavailable. The reference page says zero-byte files need `XCOPY`, which
requires verification against the pinned Windows version before enforcing it.
Verify omitted destinations, binary and text `1A` handling, option placement,
wildcards, joining, overwrite policies, existing/self targets, redirection,
errors, partial writes and status against each profile with bounded timeouts.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 5), run as
`cmd /d /c "..."` with empty standard input.

- Success prints `        1 file(s) copied.` (eight blanks before the count).
  With wildcards each source name is printed as given first
  (`w\f1.txt`, `w\f2.txt`, then `        2 file(s) copied.`).
- Existing destinations are overwritten without asking, with or without `/y`,
  and also with `echo y|` or `echo n|` piped in, because this is not an
  interactive prompt context. (The prompt itself was not observed.)
- Copying into an existing directory puts the file inside it.
- `copy a+b c` prints both names and `1 file(s) copied.`; the result is `a`
  followed by `b` and a trailing Ctrl+Z byte (text-mode concatenation).
- A missing source prints `The system cannot find the file specified.`,
  level 1. A copy onto itself prints `The file cannot be copied onto itself.`
  and `        0 file(s) copied.`, level 1.
- `copy` without arguments prints `The syntax of the command is incorrect.`,
  level 1.
