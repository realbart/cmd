# Interactive prompt

**Result:** Implement the Windows-style prompt, command history, editing and
completion, with `PROMPT` expansion and platform terminal resizing. Keep
prompt state per session; handle EOF, interrupts and terminal restoration.

Provide DOSKEY-compatible interactive command recall and line editing even
when the host terminal does not provide Windows console behavior. The
`DOSKEY` utility and its macros are also required; research and implement its
commands and flags through the command-flag workflow. Do not rely on a terminal
emulator alone to supply this behavior. Neither feature is implemented yet.

**Acceptance:** An end-to-end interactive test changes `PROMPT`, edits and
executes commands, uses history and completion, resizes and exits. Document
profile-specific prompt codes and differences instead of hard-coding claims.

## Implemented subset

The internal `PROMPT [text]` command sets the raw session `PROMPT` template.
An invocation without text restores `$P$G`. Runtime `/?` and `HELP PROMPT`
document the prompt codes currently implemented by rendering: `$A`, `$B`, `$C`,
`$E`, `$F`, `$G`, `$L`, `$P`, `$Q`, `$S`, `$_` and `$$`. The next interactive
prompt renders the changed value immediately.

The interactive line editor provides DOSKEY-style per-session recall and
completion. Up/Down escape sequences recall submitted command bytes, and Tab
completes an internal command or a visible file/directory name. The host
terminal remains in canonical mode, so the terminal delivers its typed line
before Bat interprets these sequences; existing terminal ownership and child
process restoration semantics are unchanged.
