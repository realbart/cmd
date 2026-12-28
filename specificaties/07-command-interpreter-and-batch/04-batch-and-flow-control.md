# Batch execution and flow control

**Result:** Execute `.bat` and `.cmd` files, tracking source position and
call frames. Implement the selected profile's `CALL`, `GOTO`, labels,
`IF`, `FOR`, `SHIFT`, `EXIT`, `REM`, echo and batch invocation semantics,
including nested invocation, direct transfer versus `CALL`, and cleanup.

**Acceptance:** Reference-based tests cover parameters beyond nine, SHIFT,
missing/duplicate labels, recursion, subroutines where supported, early exit,
conditional flow, errors and CRLF/LF. Infinite loops terminate under harness
timeouts; do not invent a 16-level nesting limit without evidence.
