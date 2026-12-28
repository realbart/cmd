# Installation layout and unattended operation

## Scope and defaults

Deliver Rust-native packages for Linux, Windows and macOS with documented
noninteractive installers. Paths below are specified defaults, not claims
that packages already exist. Support both a shared installation, which may
require one-time administrator authorization, and a user-local installation
that needs no elevation. Starting `bat` and its per-user daemon never needs
an administrative confirmation. Do not silently overwrite an unrelated
host `bat` or `cmd`, particularly the Windows system `cmd.exe`.

## Shared installation

| Purpose | Linux | macOS | Windows |
|---|---|---|---|
| Host client | `/usr/local/bin/bat` | `/usr/local/bin/bat` | `%ProgramFiles%\Bat\bat.exe` |
| Explicit product `cmd` host launcher | `/usr/local/libexec/bat/cmd` | `/usr/local/libexec/bat/cmd` | `%ProgramFiles%\Bat\cmd.exe` |
| Daemon and native session helpers | `/usr/local/libexec/bat/` | `/usr/local/libexec/bat/` | `%ProgramFiles%\Bat\bin\` |
| DOS external command artifacts | `/usr/local/share/bat/dos/` | `/usr/local/share/bat/dos/` | `%ProgramFiles%\Bat\dos\` |
| System default configuration | `/etc/bat/config.ini` | `/Library/Application Support/Bat/config.ini` | `%ProgramData%\Bat\config.ini` |

`batd` is started on demand as the invoking OS user, not as a shared
privileged service. Shared installation files and defaults are writable only
by their authorized owner/administrator.

## User-local installation and runtime

For Linux use `${XDG_DATA_HOME:-~/.local/share}/bat/` for the package,
`~/.local/bin/bat` as the host launcher and the package's `bin/`, `libexec/`
and `dos/` for its `cmd`, daemon/helpers and DOS artifacts respectively.
For macOS use `~/Library/Application Support/Bat/` for the package with the
same subdirectories and `~/.local/bin/bat` as the host launcher.
For Windows use `%LOCALAPPDATA%\Programs\Bat\`, with `bat.exe`, `cmd.exe`,
`bin\` and `dos\` as in the shared layout.

User configuration overrides system defaults and is read from:

- Linux and macOS: `~/.bat/config.ini`.
- Windows: `%APPDATA%\Bat\config.ini`.

The format and keys are defined in the
[configuration specification](../01-contracts-and-platform-scope/05-configuration-file.md).

On Linux and macOS the shared daemon's rendezvous directory is
`~/.bat/run/<host-name>/`, containing `batd.lock`, `batd.sock` and
`batd.log`. `~` is the home directory from the OS account database, not the
`HOME` variable, so that the environment and concurrent logins cannot start
two daemons. The host name separates machines that share a network home; each
of them runs its own daemon. `~/.bat` and the directories below it are owned
by the user with mode `0700` and are not symlinks. Create and inspect them
securely; reject foreign ownership, symlink substitution and unsafe
permissions with an explicit error.

An account without a usable home directory gets a private daemon per outermost
invocation, without a published rendezvous; see the
[per-user singleton](../03-server-and-sessions/12-per-user-singleton.md) for
when this applies and how it behaves.

On Windows use `\\.\pipe\Bat-<user-SID>-v1` with an ACL restricted to that
user and appropriate system principals and a per-SID singleton mechanism.
Authenticate peers in both directions: path names, permissions and
environment variables alone are insufficient.

Only one shared daemon per OS user may run even when user-local and shared packages
coexist; their clients must connect to the compatible existing authority or
report a version conflict. They must never attach to another user's daemon.
System defaults, user overrides and active runtime mappings are distinct;
changes made during a session affect only that user's live daemon.

Installer-supplied DOS artifacts retain `.exe` or `.com` suffixes. On Linux
and macOS set regular DOS files non-executable, for example mode `0644`;
client, daemon and helper programs are executable. Protect artifacts against
other users' modification. Windows ACLs similarly protect installed files.
The DOS directory is added to the product session's virtual `PATH`, not to
the host PATH by default. A host alias named `cmd` is optional only when it
does not collide; the explicit product launcher must always be available.

Logs are user-private by default and must not contain imported secrets.
Linux hidden-attribute exceptions remain in memory and disappear at daemon
shutdown. Extracted modules use a protected OS temporary location, not
necessarily a RAM drive, and are cleaned up. Do not place session tokens
in world-readable locations.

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
  and is separate from the per-session DOS PATH. Normal client startup
  discovers or starts the user's daemon without interactive confirmation.
- Upgrades handle active per-user daemons and version conflicts explicitly;
  uninstallation removes only installation-owned files. Configuration and
  logs remain unless their removal is explicitly requested.
- Document clean-machine prerequisites, exact commands, paths, permissions,
  configuration precedence, troubleshooting and cleanup. An alternate
  installation prefix is allowed but must not cause another daemon for the
  same user.

## Acceptance

On native Linux, Windows and macOS, run unattended clean user-local and
shared install, invocation, upgrade, repair and uninstall in disposable
isolated machines. Assert exact paths, modes/ACLs, no overwrites, collision
errors and activation without repeated elevation. Two users must receive
separate mutually inaccessible daemons, while two clients of one user with a
usable home share its daemon, including when their `HOME`, `XDG_RUNTIME_DIR`
or `TMPDIR` differs. An account without a usable home can run a batch file
through a private daemon that leaves nothing behind.
Test configuration precedence, idle shutdown/reactivation, DOS
directory in the session PATH and no host PATH mutation. Exercise failed
installation and rollback. Every check and cleanup has a timeout; unavailable
platforms are reported, not passed.
