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
