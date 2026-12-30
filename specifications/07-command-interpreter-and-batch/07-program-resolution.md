# Program resolution and execution

**Result:** Specify built-in precedence, current-directory/PATH search,
extension and profile-specific PATHEXT order, `.bat`/`.cmd` dispatch and
native executables. Files whose names end in `.bat` or `.cmd` are always run
by `bat` itself, even with native execute permission, so that one that starts
with a shebang naming `bat` cannot start itself in a loop. On Unix, any other
file with effective native execute permission
is started natively, including when its name ends in `.exe`. For a file
without native execute permission, use the Windows-style extension and
product-dispatch rules instead; extension alone must not make an executable
native program into a product module. Resolve trusted shipped utilities using their actual
on-disk `.exe` or `.com` native Rust artifact and registration; see
[native modules](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md).
Native external processes receive native CWD and explicit
argument/environment treatment.

On Unix, the current host-program search checks effective execution access,
not merely whether any execute mode bit is set; an inaccessible candidate
does not hide an executable later in the search.
When searching for a bare name, PATH entries that are files rather than
directories, including symlinks to files, are skipped. Explicit paths still
report a non-directory error; ambiguous names and other lookup errors are not
silently skipped. Windows-style extension and product-module dispatch are
not implemented yet. When native execution reports an unrecognized format,
both prompt and direct-program routes use the existing `/bin/sh` fallback;
that shell can itself alter environment variables.

**Acceptance:** Tests distinguish a built-in from shadowing files, verify
search order and missing/not-executable errors, run batch and native probes,
verify that a `.bat` or `.cmd` file is interpreted by `bat` whether or not it
has execute permission (also when it starts with a shebang), while other
executable files stay native, and verify that removing a shipped external command's file prevents its
normal file-based resolution.

## Observed on Windows 11 (10.0.26200.10251)

From `tests/windows/open-questions-2.cmd` (group 12):

- A batch file found through PATH keeps the typed name in `%0` (`p4`); `%~f0`
  is the full path where it was found, `%~dp0` its directory with a trailing
  backslash; this does not change when the current directory changes or when
  it is started with `call`.
- The same name in quotes (`"p4"`) still finds the file but `%0` is `"p4"` and
  `%~f0` is the current directory plus `p4` (not the found path).
- A name with blanks needs quotes for arguments (`"spaced name.bat" a b` gives
  `%0` = `"spaced name.bat"`, `%1` = `a`); inside `cmd /c` the unquoted
  `spaced name.bat` and `spaced name` were also found (no arguments).
- An unknown command prints `'name' is not recognized as an internal or
  external command,` / `operable program or batch file.` and sets 9009.
