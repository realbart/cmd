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
   and do not inject another copy. Never add it to the invoking host shell's
   environment. Ensure product `cmd` and external utilities resolve from it.
4. Define and test empty and relative entries, unmapped paths, semicolons in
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

**Acceptance:** Two sessions started with different environments and CWDs
receive their own translated values.
Verify the DOS directory is present once and its commands resolve, including
an already-present directory, `-m` overlapping roots and paths with spaces.
Changes do not leak to the invoking process, another
session or another user. Test native child environment conversion, empty,
relative and unrepresentable entries, case collisions and absent PATH. Do
not log secrets from the imported environment.
