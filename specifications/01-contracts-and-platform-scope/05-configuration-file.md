# Configuration file and startup scripts

**Result:** Read validated system and user configuration, including mount
points, exclusions and optional startup scripts. The product never writes these
files by itself.

The locations, precedence, INI format, mounts, exclusions and startup scripts
are agreed. Key names, defaults, detailed rules and the later candidates are
proposals until the step that implements them confirms them.

## Files and precedence

| Scope | Linux | macOS | Windows |
|---|---|---|---|
| System | `/etc/bat/config.ini` | `/Library/Application Support/Bat/config.ini` | `%ProgramData%\Bat\config.ini` |
| User | `~/.bat/config.ini` | `~/.bat/config.ini` | `%APPDATA%\Bat\config.ini` |

`~` is the home directory from the OS account database. An account without a
usable home has only the system file.

Later sources override earlier ones, per key and per mount point: built-in
defaults, system file, user file, documented environment variables, command
line. A missing file is not an error. A file that exists but cannot be read or
parsed, or that has an unknown key or invalid value, is reported with file and
line, and nothing is run.
Configuration must be a regular file; a FIFO is rejected without waiting for a
writer. On Linux the path is pinned and checked before it is opened for reading,
so a replacement cannot cause a device to be opened. This requires
`/proc/self/fd`; failure to reopen is reported, not treated as a missing file.
Symlinks to regular configuration files remain supported.

The user file and the scripts it names must be owned by that user or an
administrator and not writable by others; the system file and its scripts must
be writable only by an administrator. Otherwise report an error.

Relative paths are resolved against the directory of the file that names them;
a leading `~` means the user's home. Script and native paths are native paths.

All settings are read when `bat` starts, so a change applies to new sessions.
Nested interpreters and `START` keep the settings of their parent.

## Format

An INI file named `config.ini`, UTF-8, with or without BOM, with LF or CRLF
line endings. INI has no standard, so these rules apply:

- A line is empty, a comment, a `[section]` header or `key=value`. A comment
  is a whole line starting with `;` or `#`; there are no trailing comments.
- The key ends at the first `=`. The value is the rest of the line. Spaces
  around key and value are trimmed. Quotes and backslashes are ordinary
  characters; there is no escaping.
- Section and key names are case-insensitive.
- A list is written by repeating its key. Repeating any other key within one
  file is an error.
- Every section and key is optional.

```ini
[mounts]
A:\=/
C:\Users=/home
H:\=~
W:\=~/work
; an empty value: nothing here (no Z: drive)
Z:\=

[exclude]
native=~/.ssh

[startup]
autorun=autorun.cmd
interactive=interactive.cmd

[environment.default]
; only if the caller did not set the variable
TEMP=A:\tmp

[environment.set]
; overrides the caller's value
PROMPT=$P$G

[environment]
; do not import from the caller
remove=LD_PRELOAD
; also translate to virtual paths
path_variables=MY_LIB_PATH
path_prepend=A:\opt\tools
```

Environment settings are applied after the
[environment import](../06-virtual-paths-and-environment/05-environment-import.md).

## Mount points and exclusions

A mount shows a native directory at a virtual location: a drive root (`A:\`)
or a directory below one (`C:\Users`). `-m` accepts the same, for example
`-m C:\Users=/home`; `-m c=/foo/bar` remains short for `C:\`.

Volume label and serial overrides follow the virtual-volume identity,
fallback and mutation rules in
[virtual volume identity](../06-virtual-paths-and-environment/10-volume-identity.md).

- A mount hides whatever its location would otherwise contain; the deepest
  mount wins. It works whether or not that directory exists on disk.
- An empty value (`C:\home=`, also with `-m`) means there is nothing at that
  location: a file or directory inherited from a parent mount is hidden, and a
  drive root makes the drive not exist. It also replaces an earlier mount of
  the same point, without revealing what lies underneath. A deeper mount below
  an empty directory is allowed, with the virtual parents described below.
- Missing parent directories of a mount, including a drive without a root
  mount, are listed as read-only virtual directories holding only the mounts.
- One native directory may be mounted more than once. Converting a native path
  uses the **last** mount whose native root contains it, even if an earlier
  mount is more specific. Mounts therefore normally go from general to
  specific. A mount is skipped if the resulting virtual path is excluded or
  hidden by a deeper mount or empty value.
- Mount order is built-in, system file, user file, then `-m`; within a file or
  command line, the order as written. Redefining a mount point makes it the
  latest. A virtual path that is already known is never rewritten to another
  mount.

```ini
[mounts]
A:\=/
C:\=~/c
C:\Users=/home
; same directory as C:\Users and later: /home/bart shows as H:\bart
H:\=/home
```

  Adding `-m Z:\=/` to this shows `/home/bart` as `Z:\home\bart`.

An exclusion removes a native file or directory, with everything below it,
through every mount, also when reached through a symlink:
`native=~/.ssh`.

Mounts and `-m` apply to the session that reads them and to its nested
interpreters and `START`. Mappings to share with running sessions are made with
`subst`; see [shared state](../04-shared-state/README.md).

Hidden and excluded entries are not listed and behave as not found; creating
something in their place is denied. A mount of an excluded native directory is
an error. Exclusions from all sources add up. Wildcards are not supported.

```ini
[mounts]
C:\=/
C:\Users=/home
; /home is already visible as C:\Users
C:\home=

[exclude]
native=~/.ssh
```

Empty values and exclusions limit what the product and its internal commands
see.
They are **not a security boundary**: native programs started from a session
keep the user's normal filesystem access.

## Startup scripts

The scripts are batch files run by the product interpreter in the session's own
context, so their variables, current directory and drive remain.

- `autorun` corresponds to the `AutoRun` value of Windows `cmd.exe`. It runs
  before the command of `-c`/`-k`, before an interactive prompt and for a
  nested `cmd`. `bat -d`, or `/D` on `cmd` as in `cmd.exe`, skips it, and also
  skips `interactive`.
- `interactive` runs only when the session shows a prompt and both input and
  output are terminals.
- A script named in the user file replaces the one of the same kind in the
  system file; an empty string disables it.
- A configured script that is missing or not permitted is an error. The exit
  status of a startup script does not replace that of the requested command.
- Output of `autorun` goes to the session's normal streams; scripts used by
  batch jobs should therefore be silent.

## Later candidates

Not part of the first version. Each needs its own decision and tests; until
then the key is unknown and rejected.

| Area | Candidate settings |
|---|---|
| Compatibility | profile (`modern`, `dos622`, `win95`), command extensions (`/E`), delayed expansion (`/V`) |
| Text | encoding of batch files (UTF-8, CP437, CP850), default code page, line ending written by redirection, Unicode output (`/U`, `/A`) |
| Locale | format of `%DATE%`, `%TIME%`, numbers and message language; scripts often parse these |
| Diagnostics | configurable warning verbosity; exact settings and levels remain to be decided |
| Files | handling of names differing only in case, dot files as hidden, mode or umask of new files, following symlinks, reserved names such as `CON` and `NUL` |
| Programs | `PATHEXT`, running native executables and `#!` scripts, an explicitly chosen runner for Windows executables, names that must not resolve to host programs |
| Unattended runs | maximum run time of a command, maximum `CALL` nesting, answer to prompts such as "Terminate batch job (Y/N)?" without a terminal, propagation of `SIGTERM` |
| Terminal | colors, mouse reporting, window title, command history size and file, completion character |
| Administration | settings in the system file that users cannot override |
| Invocation | `--config FILE` and `--no-config` for services without a home |

## Acceptance

With bounded tests in isolated directories: no files; system only; user
overriding system per key and mount point; removing a mount; a mount on a
subdirectory and on a drive without a root mount; empty values and native
exclusions, including listing, opening, creating and symlinks; reverse
translation where the last mount wins, also over a more specific one and after
redefinition; environment default,
set and remove; `-m` and environment variable precedence. Invalid syntax,
unknown key, invalid value and unsafe ownership or permissions each produce an
error naming the file. `autorun` runs for `-c`, `-k`, interactive and nested
sessions and is skipped by `-d` or `/D`; `interactive` does not run for `-c` or
redirected streams; variables set by a script are visible to the command.
