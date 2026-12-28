# Initialize and update mappings

**Result:** At each user's daemon startup create that user's mapping table
from system-wide defaults overlaid by user configuration. On a fresh Linux
installation assign `/` to `A:`, the first free drive letter.
Apply user overrides per drive letter rather than replacing unrelated system
defaults; document an explicit way for user configuration to remove a
default mapping. Later runtime updates do not write either configuration
file unless a future feature explicitly requests persistence.
Accept repeated explicit mappings such as `-m c=/foo/bar`, with case-insensitive
letters and native absolute roots. Initial mappings are established before
the first session starts. Later invocations may add or replace mappings
atomically. Validate roots, permissions, duplicates and malformed values.

On Windows preserve access to real drives unless explicitly remapped; the
exact startup discovery and policy for explicitly assigning `A:` while `/`
already uses it are decision gates. Do not silently drop either mapping.
An invocation that cannot apply its requested mapping must fail explicitly.

**Acceptance:** A fresh Linux daemon exposes `A:\` as `/`; `-m c=/foo/bar`
exposes `C:\` as `/foo/bar`, and a later invocation can add or replace a
mapping visible to another session of the same user, but not another
user's daemon. Test system/user configuration precedence. Exercise duplicate letters,
nonexistent paths, spaces, invalid syntax, startup races and restart.
