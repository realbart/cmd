# DIR

**Status:** `DIR /B` initial subset; full layout not implemented or validated
against MS-DOS 6.22. [Source](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/dir)

**Windows 95 observation:** Only the latter part of the reference help was
visible; its complete switch set has not yet been captured. The options
below come from modern documentation and must not be assumed to exist in
Windows 95. See [reference observations](../windows-95-reference-observations.md).

List directory entries and, unless a compact format is selected, their
metadata and storage totals.

```text
DIR [drive:][path][pattern] [options]
```

Patterns may include `*` and `?`; more than one name may be supplied. The
reference's wildcard matching can include short names, so ordinary host glob
rules are not necessarily equivalent.

| Option | Modern Windows reference meaning |
|---|---|
| `/P` | Pause between screens. |
| `/W`, `/D` | Wide listing; `/D` orders entries by column. |
| `/B` | Bare names, without the normal detail and summary. |
| `/S` | Include matching entries in subdirectories. |
| `/A[:attributes]` | Filter attributes; without a filter include hidden and system entries. Prefix a letter with `-` to exclude it. |
| `/O[:order]` | Sort by name `N`, extension `E`, directories first `G`, size `S`, or date `D`; prefix `-` to reverse an ordering. |
| `/T[:field]` | Select creation `C`, access `A`, or write `W` time. |
| `/Q` | Show ownership. |
| `/L` | Use lowercase names. |
| `/N`, `/X` | Long layout; `/X` additionally displays available short names. |
| `/C`, `/-C` | Enable or disable digit-group separators. |
| `/4` | Show four-digit years. |
| `/R` | Show alternate data streams. |
| `/?` | Show command help. |

Attribute selectors include `D` directory, `H` hidden, `S` system,
`L` reparse point, `R` read-only, `A` archive and `I` not indexed. Without
`/A`, hidden and system entries are normally omitted.

```text
DIR *.txt /B
DIR C:\work /A:H
DIR /S /O:N
```

## Compatibility and tests

## Implemented subset

- Plain `DIR` selects the detailed long-list renderer.
- `DIR /B` lists non-hidden entries in one directory as bare names, one per
  line, in case-folded name order.
- An optional quoted or unquoted path may name a directory, or combine a
  directory with one `*`/`?` filename pattern. The option may precede or follow
  the path.
- `/L` lowercase-displays entry names and does not select name sorting. When no
  explicit sort option is present, the order is the filesystem's enumeration
  order. It may precede or follow `/B`.
- `/D` selects a wide column presentation. Attached terminal output uses the
  terminal width. Redirected/non-terminal output uses 80 columns. Directories
  are bracketed; rows contain
  as many equal-width cells as fit, with at least one column, and cells are
  padded to the longest displayed name plus two spaces. `/D` may be combined
  with `/L`; this subset has no headers or summaries.
- `/W` selects the same wide renderer and can be combined with `/L`. `/D`
  remains a distinct parsed option so later column-sorted behavior can diverge
  without parser changes.
- `/4` is accepted beside `/B`, `/D` or `/W` and records four-digit-year
  intent. The current bare/wide renderers have no date fields, so their bytes
  are unchanged; detailed output will consume this typed option later.
- `/C` and `/-C` record whether thousands separators are enabled. The detailed
  renderer will consume this value; bare and wide name output is unchanged.
- `/N` selects the long-list layout. This is the current default detailed
  form on the measured Windows 11 profile: date/time, type or size, optional
  owner/short-name fields and the long name. The initial implementation prints
  only a modified timestamp, a 17-column `<DIR>`/byte-size field and the name.
- `/P` records that output should pause page by page. Until the shared terminal
  paging service exists, redirected output and current presentation bytes are
  unchanged; interactive paging remains explicitly unavailable.
- `/Q` records that the owner should be shown. Until owner metadata and culture
  rendering exist, current name output is unchanged.
- `/R` records that alternate data streams should be displayed. Until stream
  enumeration exists in the filesystem service, current name output is
  unchanged and no host-native stream traversal is attempted.
- `/X` records that short names should be shown. Until centralized short-name
  metadata exists, current output is unchanged; DIR does not fabricate 8.3
  aliases.
- `/Q` or `/X` may be used without `/N` and still selects detailed output.
  Windows 11 formats owner after the size/short-name columns and before the
  long name. `/X` reserves a 12-character short-name column; absent aliases are
  blanks.
- `DIR /Q /X` therefore has the same detailed output mode as `/N`, with owner
  and short-name columns enabled. It is not a bare or wide mode.
- The filesystem enumeration service supplies typed kind, byte size and
  modified/created/accessed timestamps. DIR's renderers consume this record
  rather than querying native metadata directly.
- `/N` explicitly selects the same initial detailed renderer as plain `DIR`.
- Detailed `/N` starts with ` Directory of <virtual path>` and one blank line.
  The leading space is intentional: it follows the recorded Windows 11 output
  style; Wine may omit it. The path comes from the shared shown-path resolver.
  `/B` never adds a header.
- Volume label and serial are resolved per virtual volume, not inferred from
  the leaf directory in which `DIR` happens to run. See
  [virtual volume identity](../../06-virtual-paths-and-environment/10-volume-identity.md).
- Detailed `/N` appends two summary rows:
  - file count and total regular-file bytes;
  - directory count and available bytes on the filesystem/volume shown by the
    listed directory.
- Names beginning with `.` are hidden by the Linux attribute model and are
  omitted without an explicit attribute filter.
- An entry hidden or replaced by a deeper virtual mount is omitted. In
  particular, `C:\home=` must not leave the native `/home` entry visible in
  a listing of `C:\`.
- `DIR /?`, `HELP DIR` and `HELP.EXE DIR` use the shared help page.
- Any switch other than `/B`, `/C`, `/-C`, `/D`, `/L`, `/N`, `/P`, `/Q`, `/R`,
  `/W`, `/X`, `/4`, or
  the
  complete `/?`
  argument
  reports
  `DIR option is not supported: /Z` (with the typed option) and sets status 1.
  Options are not reinterpreted as file paths.
- No matches and path/read errors report status 1. A successful listing,
  including an empty valid directory, sets status 0.

## Still open

- Default detailed listing:
  - volume label and serial header;
  - displayed virtual `Directory of ...` path;
  - `.` and `..` entries where the selected profile shows them;
  - file/date/type/size columns;
  - file and directory counts;
  - total file bytes and free bytes;
  - locale-aware date/time and number grouping.
- Wide-format headers and summaries, plus terminal-width selection and paging.
- Wide-format headers and summaries, plus paging.
- Detailed recursive headers, remaining attributes, ownership, short names and
  alternate streams.
- Multiple patterns, path patterns spanning directories, exact Windows
  wildcard and 8.3 semantics, no-match message text, and redirected/paged
  output.
- `DIRCMD` presets and explicit command-line override semantics.
- Migration from the host-wide help renderer to a DIR-owned declaration and
  module-local runtime help.

## Typed option model for implementation

The earlier C# `DirCommand.cs` is a local implementation reference for option
shape and precedence, not proof of Windows compatibility. Use it to standardize
DIR's parsed state:

```text
BareNames
WideFormat
Lowercase
Recursive
ThousandSeparator
AttributeFilter
SortKey
SortReverse
GroupDirectoriesFirst
TimeField
Pause
ShowShortNames
ShowOwner
Pattern
```

Required flag/value separation:

- Simple flags: `/B`, `/C`, `/-C`, `/D`, `/L`, `/S`, `/P`, `/Q`, `/R`,
  `/W`, `/X`, `/N` and `/4`.
- Valued options: `/A[:attributes]`, `/O[:sort-order]` and
  `/T[:time-field]`.
- `/A` without a value means “include hidden/system entries” and differs from
  the default exclusion filter; `/A:value` explicitly filters attributes.
- `/O` values may combine name `N`, extension `E`, size `S`, date `D` and
  directory grouping `G`; `-` reverses sorting. Preserve Windows ordering rules
  and the multiple-key processing order documented by Microsoft rather than
  assuming sequential independent sorts.
- Multiple `/A` attribute values are conjunctive; a leading `-` negates that
  selector.
- `/T` selects write `W`, creation `C` or access `A` as the time field.
- `/D` is a wide/column-oriented form; `/N` and `/X` are detailed-list
  presentation concerns rather than filesystem-selection operations.
- Date and time fields are raw metadata until the rendering phase. Rendering
  requests short date/time strings and thousand-separated integers from the
  central culture service; DIR does not hard-code locale patterns.
- Until the culture provider exists, the explicit deterministic DIR fallback is
  UTC ISO-like `YYYY-MM-DD HH:MM`; without `/4`, the year uses two digits.
  This is a product fallback, not a Windows compatibility claim.
- `/B` suppresses headers, summaries and dot-directory entries.
- `/B` overrides `/W` for presentation. `/B` with `/S` later supplies
  one full path per line rather than a detailed or wide listing.
- Multiple filename operands are accepted by the modern target and separated
  as words, commas or semicolons. Wildcards include the Windows 8.3 short-name
  matching behavior, which remains a separate implementation decision.
- `/S` affects recursive enumeration only; file matching and mount visibility
  are still supplied by the shared filesystem service.
- `/S /B` recursively lists full virtual paths for matches, visiting entries in
  each directory in case-folded order and never following symlink directories.
  Detailed `/S` renders a complete header, rows and summary for each visible
  directory in depth-first order.

Defaults and presets:

- Plain DIR excludes hidden/system entries unless an explicit attribute filter
  changes selection.
- `/O[:sort]` accepts `N` name, `E` extension, `S` size, `D` modified time and
  `G` directory grouping. `-` reverses the following criterion; multiple keys
  are processed in written order. Bare `/O` means `G` then `N`.
- `/T[:field]` selects `W` modified, `C` creation or `A` access time for
  detailed rows and `/O:D`.
- Accepted `/A` subset uses `H` (dot-name hidden), `D` (directory) and `L`
  (native symbolic/reparse link), with `-` negation. `/A` without a value
  includes hidden entries. Other Windows
  attributes remain not accepted.
- Thousand separators default on for the detailed numeric layout.
- Environment `DIRCMD` is parsed with the same declaration as command-line
  options.
- An explicitly supplied command-line switch overrides `DIRCMD`; an absent
  switch inherits the preset. Negated forms override positively enabled preset
  values.
- Attribute, sort and time values retain the same explicit/implicit distinction
  needed for correct preset precedence.

Filesystem query results and formatting remain separate. Attribute matching,
sorting and grouping operate on a shared typed entry record. The output mode
does not change the underlying traversal or mount-exclusion rules.

Wine does not need to implement every target option for this model to be used.
Availability is validated per option against the selected Windows/CMD and
historical profile. If Wine cannot serve as reference evidence for an option,
use another approved reference or mark that option unverified; do not omit it
from the typed model merely because Wine lacks it.

**Acceptance:** `DIR /B` lists bare sorted entries without hidden names, supports
a quoted directory and one filename wildcard, emits no extra newline for a
file's content, preserves virtual path and drive behavior, and shares direct
and external help bytes. Unsupported switches produce the option diagnostic
instead of a path error.
`DIR /B /L` and `DIR /L /B` produce identical lowercase bytes.
`DIR /D` uses terminal columns when attached and deterministic 80-column row
output when redirected; paging remains open. `DIR /W` is byte-identical to `DIR /D`
in this subset. Runtime `/?` lists every currently accepted flag (`/B`, `/C`,
`/-C`, `/D`, `/L`, `/N`, `/P`, `/Q`, `/R`, `/W`, `/X`, `/4`) and labels
service-blocked flags as not yet implemented. `/A`, `/O`, `/S` and `/T` remain
target work in this spec and are omitted from runtime help until accepted.

Linux hidden-file behavior follows the separately agreed
[attribute model](../../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).
Owners, short names, alternate streams, sorting and timestamps require
platform-specific decisions. Test attribute filters, wildcard edge cases,
empty results, ordering, recursion and paging against the selected reference,
including redirected output and timeout-bounded input.

Measured layout, switches and error texts on Windows 11 are in
[windows-11-dir-observations.md](../windows-11-dir-observations.md). `dir /b /s`
prints full paths without a trailing backslash.
