# Interactive prompt

**Result:** Implement the Windows-style prompt, command history, editing and
completion, with `PROMPT` expansion and platform terminal resizing. Keep
prompt state per session; handle EOF, interrupts and terminal restoration.

**Acceptance:** An end-to-end interactive test changes `PROMPT`, edits and
executes commands, uses history and completion, resizes and exits. Document
profile-specific prompt codes and differences instead of hard-coding claims.
