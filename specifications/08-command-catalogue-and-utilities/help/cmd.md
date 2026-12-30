# CMD startup parameters

**Priority:** early modern startup-parameter milestone; default target: modern
Windows. **Status:** Research draft; only `/C`, `/K` and `/Q` are implemented
in `bat` (as `-c`, `-k` and `-q`/`--quiet`). Not verified on Windows.

Original summary of the `cmd` parameters in the Microsoft reference (updated
2025-10-22), with what each needs before `bat` can offer it. `bat` keeps
Unix-style options and its existing `-c`, `-k`, `-m`, `-q`, `-h` and `-v`;
proposed names below are open decisions, not implemented. A parameter without
its prerequisite must be rejected explicitly, never accepted as a no-op.

Syntax: `cmd [/c|/k] [/s] [/q] [/d] [/a|/u] [/t:{bf|f}] [/e:{on|off}]
[/f:{on|off}] [/v:{on|off}] [string]`

| Parameter | Effect (Microsoft) | Prerequisite in `bat` | Proposed `bat` form | Status |
| --- | --- | --- | --- | --- |
| `/c` | Run `string`, then exit | none | `-c` | implemented |
| `/k` | Run `string`, keep running | none | `-k` | implemented |
| `/q` | Echo off | session echo state | `-q`, `--quiet` | implemented |
| `/s` | With `/c`/`/k`, strip the first and last quote of `string`; otherwise quotes are kept only under five conditions (one pair, no special characters inside, white space inside, names an executable) | `string` handling of the product `cmd`; `bat -c` takes literal text, so the quote rules apply to `cmd` only | none for `bat` (open) | blocked on nested `cmd` |
| `/d` | Skip AutoRun registry commands | an AutoRun equivalent (none is specified) | none until AutoRun exists (open) | blocked |
| `/a`, `/u` | Internal command output as ANSI or Unicode | an output encoding layer for internal commands | open (`--ansi`, `--unicode` are candidates) | blocked |
| `/t:bf` or `/t:f` | Background and foreground colour, hex digits 0-f | `COLOR` and terminal colour output | open (`--color bf`) | blocked |
| `/e:on`, `/e:off` | Command extensions on or off; they change `assoc call cd color del endlocal for ftype goto if md popd prompt pushd set setlocal shift start` | an extensions switch in the session and the commands that depend on it | open (`--extensions[=on\|off]`) | blocked |
| `/f:on`, `/f:off` | File and directory completion on Ctrl+D and Ctrl+F; off by default | line editor with completion | open | blocked |
| `/v:on`, `/v:off` | Delayed expansion of `!VAR!` | `!VAR!` expansion in the expander and `SETLOCAL ENABLEDELAYEDEXPANSION` | `--delayed-expansion[=on\|off]` | implemented for the command line, `-c` and `-k`; `SETLOCAL` and `^!` open |
| `/?` | Help | none | `-h`, `--help` | implemented |

Registry defaults named by Microsoft (`AutoRun`, `EnableExtensions`,
`CompletionChar`, `PathCompletionChar`, user over machine, command line over
registry) have no `bat` equivalent yet; the configuration file may take that
role (open decision).

Order of work, after the prerequisite exists: `/V` and `/E` (they change
parsing), then `/T`, `/F`, `/A`/`/U`, then `/D` and `/S`.

Sources: [cmd](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd).

**Acceptance:** per parameter, tests of default, explicit on and off,
inheritance by a nested session, invalid values, and the same semantics on
the `cmd` and `bat` routes; reference cases in `tests/reference` where a
nested `cmd` can run.
