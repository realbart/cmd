# DOSKEY

**Priority:** User-requested DOSKEY emulation; default target: interactive
command history and completion. `DOSKEY` is an external `doskey.exe` command
module, not an internal command. Runtime `/ ?` is owned by that module.
The line editor is enabled by default for interactive `bat` sessions; invoking
DOSKEY.EXE is not required to install or activate it.

## Implemented history subset

The interactive line editor keeps a command history for the current session.
After a line is submitted, Up recalls earlier entries and Down moves forward
toward the empty in-progress line. Page Up recalls the first entry and Page
Down recalls the newest entry. A recalled line may be edited before submission.

The history buffer is scoped to one interactive window/process and starts empty.
F7 and Up/Down never read or load history from another process. Command history
is not written to disk.

Non-interactive and redirected command input retains its existing byte-stream
behavior and does not use the terminal editor.

## Implemented completion subset

Tab completes the current token from an alphabetically ordered candidate list.
Without a prefix, `dir <Tab>` selects the first visible filesystem entry.
With a prefix, selection starts at the first case-insensitive match from that
point. Repeated Tab cycles through the matches. A unique match or each cycled
match adds the normal separator; names containing blanks are enclosed in
quotes. Up/Down history navigation is independent from Tab cycling.
A directory match ends at the directory name, with no automatic trailing
backslash. Backslash is typed explicitly to begin completion inside that
directory; that backslash resets the candidate cycle for the child path.

Left/Right, Home/End and insertion are interpreted from the terminal-delivered
line before execution. This preserves canonical terminal ownership and existing
child-process restoration guarantees.

F7 displays a popup-style numbered session-history list with the newest entry
selected and `▸` at the selection. The list must appear below the command
prompt and remain there while the selection moves; the reported placement
mismatch is still open. Opening it preserves terminal output above the current
prompt; Up and Down redraw only the already-open picker in place, rather than
clearing prior output or adding a permanent transcript. Enter executes the
selected entry.
The selected F7 row uses magenta text on a white background. It may wrap ANSI
capabilities or appear differently when the terminal's 35/47 palette colors
are customized, but the implementation does not change the user's palette.
F2 displays
`Enter char to copy up to:`, then copies the previous command up to but not
including the next typed character from the current cursor position.
Right Arrow and F1 copy byte `N` from the current template command when the
insertion position is `N-1`; the copied character is inserted into the current
line and the position advances. The template is the last submitted command,
or the history entry most recently selected with Up/Page Up/F7. User typing at
that position replaces the existing displayed character; it does not replace
or advance the independent template. Deleting characters changes only the
current line. Consequently, after typing `ech`, Right copies the fourth
template byte; after typing `eX`, Right still copies the third template byte;
after recalling `dir`, clearing the line, and pressing Right, the copied
sequence starts at `d`.
Right Arrow has two cursor behaviors: when the cursor is before the end of
the current line, Right moves the cursor one byte to the right without
changing or copying any template character; when the cursor is at the end,
Right copies the next template character, if any.
When the insertion position has reached the template length, Right/F1 is a
no-op; it never falls through to an older or newer history entry.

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
Normal typing starts in overstrike mode: at a cursor before the end it replaces
the current character. `/INSERT` switches to insertion and `/OVERSTRIKE`
restores the default.

`/EXENAME=exename` selects a macro buffer for subsequent definitions.
`/MACROS:ALL` lists every buffer and `/MACROS:exename` lists one buffer; default
macros use `BAT`. `/INSERT` enables insertion and `/OVERSTRIKE` replacement.
F1 copies one template character, F3 the remainder, F4 deletes through the next
typed character, F5 copies the whole template, F6 inserts Ctrl+Z, F8 cycles
history entries matching the current prefix, F9 selects by number, ALT+F7
clears history, and ALT+F10 clears macros. Ctrl+Left/Right moves by word.

Macro import requires one valid `name=text` line per record; an invalid record
reports an explicit error and no later records are silently accepted.

## Blocked corrections

See the separate [test findings](doskey-test-findings.md) for the user's
observed F7 mismatch and its evidence.

1. **F7 first-column appearance.** The user-observed Windows appearance has a
   white first-column background on every history row and a white selected
   row with purple text. Existing PTY coverage checks the selected-row SGR,
   but not the first column on unselected rows. Add a red PTY regression for
   both kinds of row, selection movement and restoration before changing the
   editor. Other terminal palettes remain unverified.
2. **F7 placement.** The user reports that the list is above the command
   prompt; it must be below it. Existing PTY tests check emitted content and
   scrollback, not the final on-screen position of the prompt and list.
   Add a separate red real-PTY regression for opening and selection movement.
3. **Right/F1 verification.** The existing PTY regression may match an earlier
   redraw and does not adequately prove both keys before end of line. Reopen
   this as a separate task with an unambiguous regression.

These corrections are blocked until the
[workflow prerequisites](../../02-test-harness-and-platform-foundation/07-unattended-agent-workflow-tasks.md)
provide protected tests, durable attempt limits, isolation and safe promotion.
The relevant editor and test files contain existing uncommitted changes.

## Next

No DOSKEY behavior listed in this document remains unspecified. Other
host-terminal-specific F-key encodings may require a compatibility profile.

Sources: [Microsoft DOSKEY reference](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/doskey),
updated 2025-10-22; popup placement and preserved prior output are based on the
user-provided Windows screenshot.

**Acceptance:** Pseudo-terminal tests exercise recall, execution, editing and
terminal restoration; the tests must use the real `bat` process rather than a
standalone editor simulation.
