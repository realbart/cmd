# Session process

**Result:** Start a distinct native session-host process for each interactive
client; attach foreground child programs to a PTY/ConPTY as required.

**Acceptance:** Each client has a distinct session-host PID; a terminal test
program receives its input and returns output to that client. The daemon
still executes the product's interpreter as specified.
