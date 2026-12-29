# Import and translate the environment

**Result:** `bat` captures its effective environment and native working
directory at invocation.
After applying system defaults, user overrides and requested mappings,
construct an isolated case-insensitive session environment:

1. Copy the caller's variables and translate its native working directory
   using the mappings. Preserve arbitrary non-path values verbatim.
2. Identify path variables with a documented schema. Split native `PATH`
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
   changes after `CD`. Never add it to the invoking host shell's
   environment. Ensure product `cmd` and external utilities resolve from it.
4. Set `HOMEDRIVE`, `HOMEPATH` and `USERPROFILE` to the user's home directory,
   translated through the same mapping: `/home/bart` becomes `A:`, `\home\bart`
   and `A:\home\bart`; with `H:\=/home/bart` they are `H:`, `\` and `H:\`.
   The home directory is `HOME` when that is an absolute path, as Linux programs
   expect, and otherwise that of the account. (`~` in settings always means
   [the latter](../01-contracts-and-platform-scope/05-configuration-file.md).)
   If no mount shows it, the three variables are not set.
5. Define and test empty and relative entries, unmapped paths, semicolons in
   native names, duplicate environment names, non-Unicode native values,
   symlinks and reverse translation for native children. Report any value
   that cannot be represented without silently changing its meaning; never
   drop an entry without a documented, observable error.

This adapts the earlier
[PATH translator](../../../../RiderProjects/bat/Context/Files/PathTranslator.cs) and
[DOS-directory prepend](../../../../RiderProjects/bat/BatD/DaemonServer.cs); their
process-global environment mutation and silent removal of unmapped/empty
entries are not requirements. A nested interpreter takes its parent's
environment instead of importing or injecting PATH again.

Current prompt implementation: representable entries are shown in order;
inherited empty non-path values remain present until deleted with `SET`.
An empty native PATH entry is shown as `.`. Unrepresentable entries are omitted
from the session PATH with a warning that gives only their count, not their
values. An unchanged PATH is passed to native children in its original native
form, including omitted entries; an explicitly changed PATH is translated
back and unrepresentable entries are omitted with a warning. Relative entries
are kept relative when their mapping permits it. If an explicitly set PATH
has no representable entries, native programs are not started: an empty Unix
PATH would instead search the current directory. A session PATH containing
non-UTF-8 bytes is reported rather than used as a different path. The DOS
directory is omitted with the same warning if no mapping can show it. Module loading, nested
sessions, and the remaining acceptance cases below are not implemented yet.

**Acceptance:** Two sessions started with different environments and CWDs
receive their own translated values.
Verify the DOS directory is present once and its commands resolve, including
an already-present directory, `-m` overlapping roots and paths with spaces.
Changes do not leak to the invoking process, another
session or another user. Test native child environment conversion, empty,
relative and unrepresentable entries, case collisions and absent PATH. Do
not log secrets from the imported environment.
