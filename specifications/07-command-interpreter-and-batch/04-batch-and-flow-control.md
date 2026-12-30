# Batch execution and flow control

**Result:** Execute `.bat` and `.cmd` files, tracking source position and
call frames. Implement the selected profile's `CALL`, `GOTO`, labels,
`IF`, `FOR`, `SHIFT`, `EXIT`, `REM`, echo and batch invocation semantics,
including nested invocation, direct transfer versus `CALL`, and cleanup.

`SHIFT` drops `%0` and moves each later parameter down by one; `SHIFT /n`
(n from 0 to 9) leaves `%0` to `%(n-1)` alone. It changes only the parameters
of the running batch file, never `%*`, and does nothing outside batch files.

A line that starts with `:` is a label or comment and is not run. `GOTO label`
continues after the first label of that name, compared without regard to case;
text after the label name is ignored. `GOTO :EOF` leaves the batch file and
keeps the error level. A `GOTO` stops the rest of its line. A missing label
reports "The system cannot find the batch label specified - NAME", sets the
error level to 1 and ends the batch file.

**Acceptance:** Reference-based tests cover parameters beyond nine, SHIFT,
missing/duplicate labels, recursion, subroutines where supported, early exit,
conditional flow, errors and CRLF/LF. Infinite loops terminate under harness
timeouts; do not invent a 16-level nesting limit without evidence.
