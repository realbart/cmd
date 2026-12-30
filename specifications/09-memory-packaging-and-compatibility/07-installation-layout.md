# Installation layout and unattended operation

## Scope and defaults

Deliver Rust-native packages for Linux, Windows and macOS with documented
noninteractive installers. Paths below are specified defaults, not claims
that packages already exist. Support both a shared installation, which may
require one-time administrator authorization, and a user-local installation
that needs no elevation. Starting `bat` never needs
an administrative confirmation. Do not silently overwrite an unrelated
host `bat` or `cmd`, particularly the Windows system `cmd.exe`.

## Shared installation

The product lives in one directory, with `bat` and the DOS command files below
it, so that it can be copied as a whole. On Linux and macOS a symlink in the
host `PATH` points to it.

| Purpose | Linux | macOS | Windows |
|---|---|---|---|
| Product directory | `/opt/bat/` | `/opt/bat/` | `%ProgramFiles%\Bat\` |
| Host launcher | `/opt/bat/bat` | `/opt/bat/bat` | `bat.exe` in the product directory |
| DOS command files, including `cmd.exe` and `command.com` | `/opt/bat/dos/` | `/opt/bat/dos/` | `dos\` in the product directory |
| Symlink in host `PATH` | `/usr/local/bin/bat` | `/usr/local/bin/bat` | none |
| System default configuration | `/etc/bat/config.ini` | `/Library/Application Support/Bat/config.ini` | `%ProgramData%\Bat\config.ini` |

Shared installation files and defaults are writable only
by their authorized owner/administrator.

## User-local installation and runtime

The product directory is `${XDG_DATA_HOME:-~/.local/share}/bat/` on Linux,
`~/Library/Application Support/Bat/` on macOS and
`%LOCALAPPDATA%\Programs\Bat\` on Windows, with the same contents. On Linux and
macOS `~/.local/bin/bat` is a symlink to it.

## Finding the DOS directory

At start `bat` looks for `cmd.exe` in the directory of its own program file,
after resolving symlinks, and in all directories below it. It does not follow
symlinked directories. The directory holding `cmd.exe` is the DOS directory and
is added to the front of the session `PATH`.

A candidate counts only if it is recognizably our `cmd`: the file carries a
marker and exports a method that only `cmd` has, with the interface version.
`bat` checks this from the file contents, without loading or running it. A
renamed other command, or the Windows `cmd.exe`, is skipped. A file that other
users can modify is skipped too: recognition says what a file claims to be, not
that it can be trusted. With several candidates the least deeply nested one
wins, then the first by name.

For the currently recognized 64-bit little-endian ELF format, the marker's
bytes must lie within its declared section. This check is not a complete ELF
validator or a module loader.

Without a valid `cmd.exe`, `bat` does not start an interpreter: it reports
where it searched and exits with an error. `--help` still works.

The search covers everything below `bat`, so `bat` does not belong directly in
a large directory such as a home directory.

For the current Cargo build, the generated `dos/cmd.exe` is tracked as a build
input as well as an output. A later build restores it if it was removed or
changed. An unchanged generated file is not replaced; Cargo may run the build
script once more after creating it before the build becomes fully cached.

## Configuration and state
User configuration overrides system defaults and is read from:

- Linux and macOS: `~/.bat/config.ini`.
- Windows: `%APPDATA%\Bat\config.ini`.

The format and keys are defined in the
[configuration specification](../01-contracts-and-platform-scope/05-configuration-file.md).

[Shared state](../04-shared-state/01-state-files.md) lives in
`~/.bat/run/<host-name>/`.

Installer-supplied DOS files retain `.exe` or `.com` suffixes. On Linux
and macOS set them non-executable, for example mode `0644`; only `bat` is
executable. Protect artifacts against other users' modification. Windows ACLs
similarly protect installed files. The DOS directory is added to the product
session's virtual `PATH`, not to the host PATH by default. There is no separate
host launcher for `cmd`; start it through `bat`.

Logs are user-private by default and must not contain imported secrets.
Extracted modules use a protected OS temporary location, not necessarily a RAM
drive, and are cleaned up.

## Installer behavior

- Ship a Rust `bat-install` utility in each unpacked release. Its required
  future interface, **not yet implemented**, is:

  ```text
  bat-install install   --scope user|system --non-interactive
  bat-install upgrade   --scope user|system --non-interactive
  bat-install repair    --scope user|system --non-interactive
  bat-install uninstall --scope user|system --non-interactive
  ```

  On Linux and macOS invoke it as `./bat-install`; on Windows invoke
  `.\bat-install.exe` from PowerShell. Use `--scope user` for the
  unprivileged paths above. `--scope system` requires a separately
  preauthorized elevated installation process; it must fail clearly
  without adequate rights and must not prompt midway through an unattended
  run. Use stable exit codes and never bypass OS security.
- Install atomically or roll back on failure, validate architecture and
  permissions, and preserve existing configuration and unrelated files.
  Never replace the system `cmd.exe` or an unrelated `bat`; report
  collisions and provide product-qualified command paths.
- An optional host PATH change for locating `bat` is explicit and reversible
  and is separate from the per-session DOS PATH.
- Uninstallation removes only installation-owned files. Configuration and
  logs remain unless their removal is explicitly requested.
- Document clean-machine prerequisites, exact commands, paths, permissions,
  configuration precedence, troubleshooting and cleanup.

`bat-install` is part of the unpacked release, not an installed file.

## Acceptance

On native Linux, Windows and macOS, run unattended clean user-local and
shared install, invocation, upgrade, repair and uninstall in disposable
isolated machines. Assert exact paths, modes/ACLs, no overwrites, collision
errors and activation without repeated elevation.
Test configuration precedence, DOS
directory in the session PATH and no host PATH mutation. Exercise failed
installation and rollback. Every check and cleanup has a timeout; unavailable
platforms are reported, not passed.
