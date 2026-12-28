# 1. Ultimate goal

## Product

Build a cross-platform, Windows-command-prompt-compatible environment: roughly
the reverse of Cygwin. The central goal is a command prompt on Linux that
behaves like the Windows command prompt and executes Windows batch files.
The same product is also intended to run on macOS and Windows. Daemons,
sessions, virtual paths, utilities and other architecture are means to this
goal, not replacements for interactive and batch compatibility.
The ultimate functional reference is Microsoft's
[Windows Commands documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands),
including current Windows `cmd.exe` batch behavior. DOS and Windows 95 are
prioritized intermediate milestones, not the final limit on functionality.
Differences between their interpreters must be researched, recorded and
tested rather than silently conflated.

Prioritize compatibility with older scripts: first implement the commands
also present in MS-DOS 6.22, and within those commands first implement the
arguments, flags and behaviors also present in MS-DOS 6.22. Next prioritize
the additional commands and flags present in Windows 95, then the remaining
modern Windows commands and flags. These priorities reflect the importance
of older scripts. Default behavior follows the Microsoft Windows
documentation where applicable; historical availability determines
priority, not an assumption that all versions behave identically. Research
DOS- or Windows 95-only items separately and keep conflicting legacy
behavior in an explicit compatibility profile.

Examples, as invoked from the host:

```text
bat -c path/to/script.cmd
bat -k path/to/script.cmd
bat -m c=/foo/bar -c path/to/script.cmd
```

The product also provides a `cmd` launcher supporting `-c`/`-k` and Windows
`/c`/`/k`. Use the product-qualified path when needed to distinguish it
from the Windows system `cmd.exe`. `-c`/`/c` execute and exit;
`-k`/`/k` execute and then enter the interactive prompt.

Option style: `bat` itself takes Unix-style options only. Inside `bat`, and for
the DOS commands including `cmd`, Windows behavior leads: `/` introduces a
switch, and `-` is accepted only where the Windows command accepts it.

## Architecture requirements

- A thin Rust client detects and, if necessary, starts the caller's per-user
  Rust daemon, connects, forwards terminal input including mouse reporting,
  displays output, and preserves exit status and terminal state.
- The daemon provides a separate command-prompt process for each client.
  The proposed split between the native session process and shared
  interpreter is specified in [architecture](04-architecture.md).
- Within the product prompt, `cmd` resolves to the product's own command
  interpreter, not accidentally to the operating system's `cmd.exe`.
- A top-level `bat` creates a session; nested `bat` or `cmd` within a
  session does not create another session or daemon.
- Interactive native programs such as bash and PowerShell must keep working
  when terminal modes change. Linux and macOS use a PTY; Windows uses ConPTY
  or an equivalent demonstrated solution.
- After the last client disconnects, the daemon remains available for a
  configurable idle period and then exits.
- Internal commands are implemented inside the interpreter. Product-supplied
  external commands exist as `.exe` or `.com` files on disk and use shared
  services rather than duplicating the virtual filesystem. Their native Rust
  modules are loaded by the product. Unix command files are not marked
  executable. When such a file is handed to Windows or Wine rather than
  the product, the goal is a clear diagnostic explaining the mistake;
  protective headers are not the normal launch path.
- Minimize installed size and memory consumption while retaining the
  required behavior. Measure the complete product and process tree rather
  than optimizing a single file at the expense of overall size or memory.

## Mappings and environment

- Map native roots to virtual Windows drive letters. By default `/` is mapped
  to the first free letter; on a fresh Linux configuration this is `A:`.
  `-m c=/foo/bar` supplies an explicit mapping.
- System-wide configuration supplies mapping defaults, overridden by
  user configuration. Each user's daemon initializes its own runtime
  registry; updates are shared by that user's sessions, not other users.
- Each new top-level session receives a copy of the invoking client's
  environment. Recognized path-valued variables are translated to virtual
  paths and the installed DOS directory is added to the session PATH;
  changes to a session's environment do not alter another session or the
  invoking shell.

## Acceptance

- Interactive commands and `.bat`/`.cmd` files run through the same interpreter,
  including quoting, batch control flow, redirection and exit status.
- Explicit mappings are visible across the same user's sessions on the shared
  daemon (see the
  [private-daemon exception](03-server-and-sessions/12-per-user-singleton.md))
  but not another user's daemon; per-session variables, current directories, input
  and output remain isolated.
- The test harness has bounded timeouts for every test and every potentially
  blocking operation, including cleanup. Native Linux, Windows and macOS
  execution is covered by an explicit platform matrix.
- Compatibility and memory use are measured, and unsupported or unverified
  behavior is reported honestly. Native programs do not automatically
  understand virtual Windows paths.
- Test incorrect `.exe` and `.com` invocation under Windows and Wine, and
  verify the diagnostic. If a platform rejects a file before its own code
  can run, record the resulting limitation as an unresolved acceptance gap,
  rather than claiming that a BAT-specific message was displayed.
- An authorized agent can execute and verify the steps unattended across
  interruptions, subject to runner, platform and permission prerequisites.
- Installation layouts and unattended installers are specified per platform.

## Remaining decisions

Exact DOS 7 edition and locale, supported command inventory, OS/architecture
matrix, idle-time default, authorization and service deployment, root-letter
collision policy, and some conflicting DOS/CMD behaviors require explicit
decisions. Proposed defaults and testable decision gates are documented in
the linked specifications; they are not claims of completed implementation.
