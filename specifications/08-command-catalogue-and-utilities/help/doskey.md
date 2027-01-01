# DOSKEY

**Priority:** User-requested DOSKEY emulation; default target: interactive
command history and completion.

## Implemented history subset

The interactive line editor keeps a command history for the current session.
After a line is submitted, Up recalls earlier entries and Down moves forward
toward the empty in-progress line. Page Up recalls the first entry and Page
Down recalls the newest entry. A recalled line may be edited before submission.

Submitted lines are also saved as a bounded 1000-entry per-user/per-host
history in `~/.bat/history/<host>`. A new process loads that history through
the shared atomic locked state protocol; an account without a usable home uses
in-memory history only. History write/read failure is reported as a warning and
does not make the command fail. Concurrent sessions append through
the same lock and never partially write a history file.

Non-interactive and redirected command input retains its existing byte-stream
behavior and does not use the terminal editor.

## Implemented completion subset

Tab completes the current token against internal command names when it is the
first word and against visible entries in the current or typed directory.
One match adds a trailing separator: a blank for a command or file and `\` for
a directory. Multiple matches extend to their case-insensitive common prefix.
Quoted file prefixes are completed and retain their opening quote. A completed
file name containing blanks is emitted inside quotes.

Left/Right, Home/End and insertion are interpreted from the terminal-delivered
line before execution. This preserves canonical terminal ownership and existing
child-process restoration guarantees.

## Still open

`DOSKEY /HISTORY` displays the current session's submitted lines in order
through the same command/session state used by the line editor. Runtime
`DOSKEY /?` and `HELP DOSKEY` share command-owned help.

Session macros use `DOSKEY name=text`; an empty text deletes the macro.
`/MACROS` (`/M`) lists macros as `name=text`, and
`/MACROFILE=virtual-path` loads definitions from a line-oriented virtual file.
Expansion is available only for a command at column one in an interactive
command line, never from batch files. The accepted substitution characters are
`$1` through `$9`, `$*`, `$T`, `$G`, `$L`, `$B` and `$$`.

Macros remain temporary session state. Persistence is explicit:
`DOSKEY /MACROS > file` saves a reloadable file and
`DOSKEY /MACROFILE=file` restores it. `/HISTORY` may be abbreviated `/H`.
`DOSKEY /REINSTALL` clears the in-memory and persistent command history.
`DOSKEY /LISTSIZE=count` sets the bounded history size from 1 through 10000 and
applies the new bound to both session and persisted entries.

Insertion/overstrike, executable-specific macro buffers and macro import errors beyond the
documented line format remain open. The first 1000-entry history policy is
product-owned until configuration is specified.

## Next

Remaining cursor word movement, F-key template editing, insert/overstrike mode
and the open utility options above.

Source: [Microsoft DOSKEY reference](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/doskey),
updated 2025-10-22.

**Acceptance:** Pseudo-terminal tests exercise recall, execution, editing and
terminal restoration; the tests must use the real `bat` process rather than a
standalone editor simulation.
