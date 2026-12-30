# Import and translate the environment

**Result:** `bat` captures its effective environment and native working
directory at invocation.
After applying system defaults, user overrides and requested mappings,
construct an isolated case-insensitive session environment:

1. Copy the caller's variables and translate its native working directory
   using the mappings. Preserve arbitrary non-path values verbatim.
2. Identify path values using the heuristic below, including in variables
   unknown to `bat`. Split native `PATH`
   using its OS list separator, translate entries using the component-aware
   last mount whose native root matches and render the product's Windows-style
   paths separated by `;`, preserving the caller's ordering. On fresh Linux,
   `/usr/bin:/bin` becomes `A:\usr\bin;A:\bin`.
3. Translate the
   [DOS directory](../09-memory-packaging-and-compatibility/07-installation-layout.md#finding-the-dos-directory),
   found at start, through the same mapping and add
   it to the session `PATH`. Following the earlier BAT implementation,
   prepend it if absent; if already present, preserve its existing position
   and do not inject another copy. An absolute symlinked entry counts when it
   resolves to that directory. Relative and empty (current-directory) entries
   remain relative, so they do not replace the stable DOS entry: their meaning
   changes after `CD`. A native child receives the session's resulting PATH,
   including the DOS directory when still present, translated to native form.
   Add it only at an explicit `bat` startup, not again when `cmd` starts a
   nested interpreter or when a child program starts. Respect a subsequent
   PATH edit or deletion. Never modify the invoking host shell's environment.
   Ensure product `cmd` and external utilities resolve from it.
4. Set `HOMEDRIVE`, `HOMEPATH` and `USERPROFILE` to the user's home directory,
   translated through the same mapping: `/home/bart` becomes `A:`, `\home\bart`
   and `A:\home\bart`; with `H:\=/home/bart` they are `H:`, `\` and `H:\`.
   The home directory is `HOME` when that is an absolute path, as Linux programs
   expect, and otherwise that of the account. (`~` in settings always means
   [the latter](../01-contracts-and-platform-scope/05-configuration-file.md).)
   If no mount shows it, the three variables are not set.
5. Define and test empty and relative entries, unmapped paths, semicolons in
   native names, duplicate environment names, non-Unicode native values,
   symlinks and reverse translation for native children. Never silently change
   a value's meaning or drop an entry without a documented, observable error.
   Outside `PATH`, leave unmapable paths unchanged instead of dropping them.

This adapts the earlier
[PATH translator](../../../../RiderProjects/bat/Context/Files/PathTranslator.cs) and
[DOS-directory prepend](../../../../RiderProjects/bat/BatD/DaemonServer.cs); their
process-global environment mutation and silent removal of unmapped/empty
entries are not requirements. A nested interpreter takes its parent's
environment instead of importing or injecting PATH again.

## Path-value heuristic

The following rules apply to whole environment values, not substrings. They
are deliberately independent of the variable's name and of whether a file
exists. `PATH` is an exception and retains its dedicated rules above, including
relative and empty entries and the DOS directory.

On import from Linux:

- A nonempty value without `:` that starts with `/` is an absolute path.
- A value containing `:` is a path list only when every colon-separated
  component is nonempty and starts with `/`. Preserve order and translate
  the separators to `;`.
- All other values remain verbatim. In particular, relative paths, empty
  values, URLs, protocol addresses and lists with mixed or empty entries are
  not parsed or partly translated.
- Translate each recognized path through the same component-aware mounts as
  `PATH`, without requiring the path to exist. Do not follow symlinks or
  normalize components in a way that changes their meaning. For example,
  `HOME=/home/user` is shown as `HOME=A:\home\user`, and
  `/opt/a:/opt/b` as `A:\opt\a;A:\opt\b` with the default mount.
- If an individual path has no mapping, leave that path unchanged without a
  warning, except for a known unrepresentable colon-containing component:
  [warn and preserve the individual path](03-virtual-path-resolution.md#linux-names-containing-a-colon).
  Other list entries are still translated if the resulting value can be
  represented unambiguously.
- If a value cannot be represented unambiguously, leave the *whole* value
  unchanged without a warning except for the known-colon case above. For example, a list
  component containing `;` cannot be represented in a `;`-separated list.
  Do not silently drop list entries or replace non-Unicode bytes.

This is a heuristic, not proof of intent: a non-path value that happens to
match is translated, and a single Linux filename containing `:` can resemble
a list. A mixed value such as `/run/example:0:1` is deliberately left alone.
Do not attempt to extract paths from such values or from protocol addresses.

At the native-program boundary:

- An imported value not explicitly changed in the session is passed with its
  original native bytes,
  including values that could not be represented in the session. This avoids
  changing aliases, ordering or non-Unicode data on a round trip. `PATH` is
  excepted because the session's startup addition must also reach native
  children.
- For a value created or changed in the session, apply the corresponding
  heuristic to the whole value: a drive-rooted absolute Windows path without
  `;` is translated to a Linux path; a `;`-separated list is translated only
  if every component is a nonempty drive-rooted absolute Windows path or an
  absolute Linux path. Preserve Linux paths and list order, and use `:`
  between native list entries. Other values remain unchanged. Apply this also
  to session-created path variables such as `USERPROFILE`; the
  Windows-specific `HOMEDRIVE` and drive-relative `HOMEPATH` are not absolute
  paths by themselves.
- Leave an unmapable path unchanged without a warning. Translate other list
  entries if the result is unambiguous. If a resulting list cannot be
  represented unambiguously, pass the whole original session value unchanged
  without a warning; never drop individual entries. `PATH` retains its
  separately documented omission and error rules.

Apart from the known-colon case, optional diagnostics for unchanged,
unmapable values may be considered later; they are not enabled by this
specification and must not expose values. Do not infer that a value is a path
merely because it contains a colon.

On Linux, including WSL, a colon in the native DOS directory cannot be escaped
as a single standard PATH entry; see [environ(7)](https://man7.org/linux/man-pages/man7/environ.7.html).
On Linux, `tests/environment.rs` checks direct access to a colon-containing
path, failed PATH searches with literal, quoted, backslash-escaped and
caret-escaped colons, and a working symlink without a colon. It checks `/bin/sh`
and Rust's native program lookup, not Windows, WSL or Wine.
If no usable equivalent path can be represented, warn and start the native
program without that entry rather than splitting it into unrelated entries.
Warning verbosity must eventually be configurable; its interface and levels
are not yet specified.

Windows PATH uses `;`, but access to a colon-containing Linux name through a
WSL provider and the effects of quoting or caret escaping there remain to be
tested on real Windows/WSL. Wine results must be recorded separately and must
not be treated as Windows evidence.

The heuristic cannot infer the format of every arbitrary value. Tests must
cover unknown names, single paths and lists in both directions, unchanged
round trips, changed values, values that merely resemble paths, mixed and
empty list entries, non-Unicode data, inaccessible or nonexistent paths,
overlapping mounts, unmapable paths in both directions and lists whose
separators would make them ambiguous.

Current implementation: representable entries are shown in order;
inherited empty non-path values remain present until deleted with `SET`.
An empty native PATH entry is shown as `.`. Unrepresentable entries are omitted
from the session PATH with a warning that gives only their count, not their
values. If the only native aliases of the DOS directory are unrepresentable,
its own translated path is prepended when available. A DOS directory containing
the native PATH separator can still be shown through a drive mapping; it is not
joined into the native PATH without a representable alias, and produces a
warning at session startup. In a prompt session, the startup native PATH
retains inherited bytes and omitted entries, and adds the DOS directory once
when shown in the session and no absolute alias is already present. An empty
inherited entry remains empty, and case-distinct native variable names are
preserved. An explicitly changed PATH is translated
back and unrepresentable entries are omitted with a warning. Relative entries
are kept relative when their mapping permits it. If an explicitly set PATH
has no representable entries, native programs are not started: an empty Unix
PATH would instead search the current directory. A session PATH containing
non-UTF-8 bytes is reported rather than used as a different path. The DOS
directory is omitted with the same warning if no mapping can show it.
Imported individual absolute paths and lists of absolute paths are shown
through the mounts, while unchanged native children retain the original
value. Unmapped and dot-component entries remain unchanged; an ambiguous
`;` leaves the entire value unchanged.
Changed individual drive-rooted paths, including `USERPROFILE`, and lists of
absolute Windows or Linux paths are translated for native children using
case-insensitive lookup. Unmapped paths and paths with dot components remain
unchanged. If a list cannot be represented with native separators, its whole
session value is passed unchanged. Otherwise ambiguous case collisions and
lookup I/O errors stop the child with an error that does not reveal the value.
The temporary shell-based `-c`/`-k` routes receive the startup session
environment. They use `/bin/sh`, which may change the environment, and `-k`
continues with the shell's current environment rather than adding DOS again.
A directly specified native program receives the same startup session
environment as a prompt-session native child.
Executable text without an interpreter uses `/bin/sh` as a fallback, which
may itself change the environment. Module loading, nested sessions, and the
remaining acceptance cases below are not implemented yet.

**Acceptance:** Two sessions started with different environments and CWDs
receive their own translated values.
Verify the DOS directory is present once and its commands resolve, including
an already-present directory, `-m` overlapping roots and paths with spaces.
Changes do not leak to the invoking process, another
session or another user. Test native child environment conversion, empty,
relative and unrepresentable entries, case collisions and absent PATH. Do
not log secrets from the imported environment.
