# Native process boundary

**Result:** Resolve the executable and working directory to native paths.
Pass arguments as data without shell injection. Translate arguments only
when a documented command-specific contract identifies them as paths; do not
rewrite arbitrary arguments heuristically. Construct a native child environment
from session state using explicit path-variable rules. Do not inject the
product-owned DOS artifact directory into native `PATH`: translate session
entries while distinguishing the product's injected entry from entries
deliberately supplied by the user. Make the native `bat` launcher discoverable
to a child of a BAT session without changing the parent host shell. This lets
that child re-enter its existing BAT session rather than create another one.

**Acceptance:** A native probe reports its actual argv, CWD and environment
for spaces, quotes, empty values and unmapped paths. Executing a virtual
executable works; a native program is not assumed to understand `C:\...`
without explicit translation. A child can invoke product `bat` and retain the
session; product-injected non-executable DOS artifacts do not accidentally
shadow native programs. Test user-authored PATH entries separately.
