# DIR on Windows 11: observed layout

Recorded with `tests/windows/open-questions.cmd` on Windows 11 (10.0.26200.10251),
locale `en-US` (`sShortDate` `M/d/yyyy`, `sTimeFormat` `h:mm:ss tt`, `iTime` 0,
`sThousand` `,`, `sDecimal` `.`, code page 437), with an empty `DIRCMD`.
Every output line below is shown between brackets so that blanks are visible.
These outputs are the reference; reproduce them byte for byte (the dates of `.`
and `..` and the volume data vary per machine).

Fixture, directory `d` (sizes in bytes, last write time):

| name | size | time |
|---|---|---|
| `a.txt` | 0 | 2020-01-02 03:04:05 |
| `b.txt` | 1234 | 2021-12-31 23:59:00 |
| `c.txt` | 1234567 | 2019-06-15 13:30:00 |
| `empty\` | directory | 2020-01-02 03:04:05 |
| `long name file.txt` | 10 | 2020-01-02 03:04:05 |
| `LONGFILENAME-for-8.3.log` | 5 | 2020-01-02 03:04:05 |
| `lower.txt` | 3 | 2020-01-02 03:04:05 |
| `UPPER.TXT` | 3 | 2020-01-02 03:04:05 |
| `h.txt` (hidden) | 2 | 2020-01-02 03:04:05 |
| `sub\` (holds `inner.txt`, 7 bytes) | directory | 2018-03-04 12:00:00 |

## Default listing: `dir d`

```
[ Volume in drive C is Windows]
[ Volume Serial Number is D6CF-E5FC]
[]
[ Directory of C:\Users\bart\AppData\Local\Temp\bat-open-questions\d]
[]
[12/30/2026  02:16 PM    <DIR>          .]
[12/30/2026  02:16 PM    <DIR>          ..]
[01/02/2020  03:04 AM                 0 a.txt]
[12/31/2021  11:59 PM             1,234 b.txt]
[06/15/2019  12:30 PM         1,234,567 c.txt]
[01/02/2020  03:04 AM    <DIR>          empty]
[01/02/2020  03:04 AM                10 long name file.txt]
[01/02/2020  03:04 AM                 5 LONGFILENAME-for-8.3.log]
[01/02/2020  03:04 AM                 3 lower.txt]
[03/04/2018  12:00 PM    <DIR>          sub]
[01/02/2020  03:04 AM                 3 UPPER.TXT]
[               7 File(s)      1,235,822 bytes]
[               4 Dir(s)  105,934,962,688 bytes free]
```

- The date is always `MM/dd/yyyy` and the time `hh:mm AM|PM` with two digits
  each (12 AM and 12 PM as in `12:30 PM`), whatever `sShortDate` says.
- After the time: one blank, a 17 character field, one blank, the name. The
  field holds the size right-aligned with thousands separators, or `<DIR>`
  preceded by three blanks and followed by nine.
- Hidden files (`h.txt`) are not listed. Names keep their case.
- The default order is by name without regard to case, directories and files
  mixed; `.` and `..` come first.
- Summary: the count right-aligned in 16 columns, ` File(s)`, the byte total
  right-aligned in 15 columns, ` bytes`; then the count in 16 columns,
  ` Dir(s)`, the free bytes (with separators, two blanks in front of 15
  characters) and ` bytes free`. `.` and `..` count as directories. The file
  and byte totals do not include directories.
- `dir` of a single file, a wildcard or a directory with a trailing `\` use the
  same layout with the header of the directory that holds the match.

## Switches

- `/b`: names only, one per line, no header and no summary, no `.` and `..`.
  `dir /b /s d` gives full paths; the entries of `d` come first, then those of
  `d\sub` (`...\d\sub\inner.txt`).
- `/w`: two columns of 27 characters; directories between brackets; the
  summary is as in the default listing.

  ```
  [[.]                        [..]]
  [a.txt                      b.txt]
  [c.txt                      [empty]]
  [long name file.txt         LONGFILENAME-for-8.3.log]
  [lower.txt                  [sub]]
  [UPPER.TXT                  ]
  ```
- `/d`: like `/w`, but filled column by column:

  ```
  [[.]                        long name file.txt]
  [[..]                       LONGFILENAME-for-8.3.log]
  [a.txt                      lower.txt]
  [b.txt                      [sub]]
  [c.txt                      UPPER.TXT]
  [[empty]                    ]
  ```
- `/x`: a short-name column of 12 characters between the size field and the
  name, blank for names that are already 8.3:

  ```
  [01/02/2020  03:04 AM    <DIR>                       empty]
  [01/02/2020  03:04 AM                10 LONGNA~1.TXT long name file.txt]
  [01/02/2020  03:04 AM                 5 LONGFI~1.LOG LONGFILENAME-for-8.3.log]
  [01/02/2020  03:04 AM                 3              lower.txt]
  ```
- `/q`: the owner (here `BUILTIN\Administrators`) between the size field and
  the name, followed by one blank.
- `/q /x`: remains detailed mode and combines a 12-character short-name
  column with a variable-width owner column before the long name. The supplied
  `C:\Users\bart` observation showed `NT AUTHORITY\SYSTEM` for `.`/`..` and
  `BUILTIN\Administrators` for the other entries; volume label, serial,
  headers and summaries remain normal.
- `/-c`: no thousands separators: `[12/31/2021  11:59 PM              1234 b.txt]`,
  `[               7 File(s)        1235822 bytes]` and
  `[               4 Dir(s)    105934962688 bytes free]`.
- `/l`: names in lower case (`longfilename-for-8.3.log`, `upper.txt`).
- `/s`: the listing of each directory (the directory itself first, then its
  subdirectories), a blank line between them, and at the end

  ```
  []
  [     Total Files Listed:]
  [               8 File(s)      1,235,829 bytes]
  [               8 Dir(s)  105,934,962,688 bytes free]
  ```
  The `.` and `..` of a subdirectory carry the time of that directory and its
  parent. A subdirectory without files prints `0 File(s)              0 bytes`.
- `/a`: also hidden files (`h.txt` sorted into place). `/ah`: only `h.txt`, with
  `1 File(s)              2 bytes` and `0 Dir(s)`. `/a-d`: no directories, so
  `0 Dir(s)`. `/ad`: only `.`, `..`, `empty` and `sub`, and `0 File(s)              0 bytes`.
- Sorting (`/o`), for the fixture:
  - `/on`: as the default. `/o-n`: the reverse, `UPPER.TXT sub lower.txt
    LONGFILENAME-for-8.3.log long name file.txt empty c.txt b.txt a.txt .. .`.
  - `/os`: by size ascending: `. .. a.txt sub empty lower.txt UPPER.TXT
    LONGFILENAME-for-8.3.log long name file.txt b.txt c.txt`. `/o-s`: `c.txt
    b.txt long name file.txt LONGFILENAME-for-8.3.log UPPER.TXT lower.txt ..
    a.txt empty sub .`. Entries of equal size are not ordered by name, and
    not simply reversed by `-`: reproduce these orders exactly.
  - `/oe`: by extension: `. .. sub empty LONGFILENAME-for-8.3.log long name
    file.txt b.txt lower.txt a.txt UPPER.TXT c.txt` (entries with the same
    extension are not ordered by name).
  - `/og`: directories first, then the order of `/oe`: `. .. sub empty b.txt
    long name file.txt LONGFILENAME-for-8.3.log lower.txt a.txt UPPER.TXT
    c.txt`.
  - `/tw /od`: by last write time, oldest first: `sub c.txt lower.txt a.txt
    empty UPPER.TXT long name file.txt LONGFILENAME-for-8.3.log b.txt . ..`.
  The orders above are the acceptance criterion.

## Errors

- A pattern with no match prints the header (volume lines, blank, `Directory of`
  line, blank) followed by `[File Not Found]`, and sets the error level to 1.
  This holds for `dir d\*.zzz` and `dir d\nope`.
- An unknown switch prints `[Invalid switch - "zz".]` (standard error) and sets
  the error level to 1.
- `dir d\a.txt d\b.txt` prints a listing per argument (header, entry, blank
  line), then the combined summary: `2 File(s)          1,234 bytes`.
- `dir d\empty` lists only `.` and `..` and ends with
  `[               0 File(s)              0 bytes]` and `[               2 Dir(s)  105,934,962,688 bytes free]`.
