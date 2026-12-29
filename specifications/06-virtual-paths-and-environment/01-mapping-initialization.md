# Initialize and update mappings

**Result:** At start `bat` builds its mapping table from system-wide defaults
overlaid by user configuration (see the
[configuration file](../01-contracts-and-platform-scope/05-configuration-file.md))
and `-m`. On a fresh Linux installation assign `/` to `A:`, the first free
drive letter. Apply user overrides per mount point rather than replacing
unrelated system defaults; an empty value in the user configuration removes a
default mapping. A mapping can be a drive root or a directory below one, and
paths can be excluded, as defined by the configuration file. Runtime updates do
not write configuration files unless a future feature explicitly requests
persistence.

Accept repeated explicit mappings such as `-m c=/foo/bar`, with
case-insensitive letters and native absolute roots. Validate roots,
permissions, duplicates and malformed values.

On Windows preserve access to real drives unless explicitly remapped; the
exact startup discovery and policy for explicitly assigning `A:` while `/`
already uses it are decision gates. Do not silently drop either mapping.
An invocation that cannot apply its requested mapping must fail explicitly.

**Acceptance:** A fresh Linux start exposes `A:\` as `/`; `-m c=/foo/bar`
exposes `C:\` as `/foo/bar` in that session only. Test system/user
configuration precedence, duplicate letters, nonexistent paths, spaces and
invalid syntax.
