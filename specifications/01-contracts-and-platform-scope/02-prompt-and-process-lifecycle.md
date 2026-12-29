# Prompt and process lifecycle

**Result:** Each `bat` is an independent process that lives as long as its
command or interactive prompt, like a Windows command prompt.

- `-c` runs the command and ends with its exit status; `-k` and no command
  continue with a prompt; `exit` ends it.
- Closing the terminal ends the interpreter and, as usual for the operating
  system, its foreground programs. A session cannot be reattached.
- One session never stops or waits for another. Nothing keeps running after the
  last one, apart from programs the user started to do so.

**Acceptance:** Normal exit, exit statuses, closed terminal and two concurrent
sessions, with bounded tests that leave no processes behind.
