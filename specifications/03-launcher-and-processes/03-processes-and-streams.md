# Processes, streams and terminal

**Result:** Programs started by the interpreter use its standard handles. The
product does not copy their input or output.

| Case | Handling |
|---|---|
| Normal | the child inherits the real terminal or the caller's streams; size changes and mouse input reach it without help |
| Redirection (`>`, `<`, `2>`, `>>`) | the interpreter opens the file and gives it to the child as that handle |
| Pipe (`a \| b`) | an operating-system pipe between the two processes |
| Internal command | writes to the interpreter's current handles |

Output is binary transparent. Relaying is only needed for the product's own
[multiplexer](../07-command-interpreter-and-batch/09-start-and-new-window.md).

- Ctrl+C and other terminal signals reach the foreground program; the
  interpreter survives them and handles them as `cmd` does.
- After each child the interpreter restores the terminal settings (canonical
  mode, echo), also when the child crashed.
- Terminal emulator modes a crashed program left on, such as mouse reporting,
  cannot be seen without relaying output. Resetting them blindly could disturb
  the surrounding terminal; whether to reset some of them is an open decision.
- A command ended by a signal has exit status 128 plus the signal number.
- The current implementation rejects a pipeline of more than 64 parts before
  starting any part, so every started part can receive forwarded signals.
- Help and version report output failures, except a closed pipe, which is
  treated as a successful early end of output.

**Acceptance:** With a test program: it sees a terminal when `bat` has one and
a file or pipe when redirected; large binary data is unchanged; a broken pipe
ends the writer; Ctrl+C ends the program and not the interpreter; terminal
settings are restored after a killed child.
