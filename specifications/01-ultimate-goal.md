# 1. Ultimate goal

## Product

The project serves two goals:

1. Run existing Windows batch files.
2. Let someone who knows the Windows command prompt, and nothing about Linux,
   manage as much of a Linux system as possible. Where Linux and Windows habits
   differ, the user should meet the Windows one: drive letters and `\` paths,
   the familiar commands and variables such as `%USERPROFILE%`.

Build a cross-platform, Windows-command-prompt-compatible environment: roughly
the reverse of Cygwin. The central goal is a command prompt on Linux that
behaves like the Windows command prompt and executes Windows batch files.
The same product is also intended to run on macOS and Windows. Virtual paths,
utilities and other architecture are means to this
goal, not replacements for interactive and batch compatibility.
The ultimate functional reference is Microsoft's
[Windows Commands documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands),
including current Windows `cmd.exe` batch behavior. DOS and Windows 95 are
prioritized intermediate milestones, not the final limit on functionality.
Differences between their interpreters must be researched, recorded and
tested rather than silently conflated.

First establish the interpreter, filesystem and other foundations needed by
commands. Research and implement the full modern `cmd.exe` startup parameter
set early, along with meaningful `bat` equivalents for most options, as
specified in [CLI and nested CMD](07-command-interpreter-and-batch/01-cli-and-nested-cmd.md).
An optional proof of concept may implement at most one external
command to validate the external-command mechanism; `WHERE`, `DOSKEY` and
`TREE` are candidates, not a selection. The intended external `cmd.exe` counts
only once its actual command-file and module route works, not merely because
the interpreter exists. Then prioritize completing the internal commands as
fully as practical before expanding the external command catalogue. Blocked
internal behavior remains visible, not silently counted as complete. After
that milestone the user will decide whether external commands should become
separate projects; do not assume the answer.

Within the active command scope, prioritize compatibility with older scripts:
first implement commands and their arguments, flags and behaviors also present
in MS-DOS 6.22, then Windows 95 additions, then remaining modern features.
Prefer frequently used commands among otherwise eligible items; `ECHO`, `CD`,
`DIR`, `COPY` and `MOVE` are initial priorities, subject to prerequisites and
historical tier. The early modern CMD-parameter milestone and optional external
proof of concept are explicit exceptions to this tier order. Default behavior follows the Microsoft Windows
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

The product's `cmd` is started through `bat`; there is no separate host
launcher. Inside the product, `cmd` accepts `/c`/`/k` and `-c`/`-k`.
`-c`/`/c` execute and exit; `-k`/`/k` execute and then enter the interactive
prompt.

Option style: `bat` itself takes Unix-style options only. Inside `bat`, and for
the DOS commands including `cmd`, Windows behavior leads: `/` introduces a
switch, and `-` is accepted only where the Windows command accepts it.

## Architecture requirements

- `bat` is a launcher: it prepares the DOS context and runs the product's
  interpreter in the caller's terminal. There is no daemon; see
  [architecture](04-architecture.md).
- Within the product prompt, `cmd` resolves to the product's own command
  interpreter, not accidentally to the operating system's `cmd.exe`.
- Interactive native programs such as bash and PowerShell must keep working.
  They use the caller's terminal or streams directly.
- The only installed files are `bat` and command files that DOS also has.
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
  user configuration. Each `bat` builds its mounts at start; `subst` mappings
  are shared by the sessions of one user, not with other users.
- Each new top-level session receives a copy of the invoking process's
  environment. Recognized path-valued variables are translated to virtual
  paths and the installed DOS directory is added to the session PATH;
  changes to a session's environment do not alter another session or the
  invoking shell.

## Acceptance

- Interactive commands and `.bat`/`.cmd` files run through the same interpreter,
  including quoting, batch control flow, redirection and exit status.
- `subst` mappings are visible across the same user's sessions but not to
  another user; per-session variables, current directories, input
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
matrix, root-letter
collision policy, and some conflicting DOS/CMD behaviors require explicit
decisions. Proposed defaults and testable decision gates are documented in
the linked specifications; they are not claims of completed implementation.
