# Streams and pipelines

**Result:** Implement profile-supported redirections and pipelines with
separate byte streams and explicit ownership. Preserve redirection ordering,
append/overwrite, `NUL`, pipe-stage state isolation and reference exit
semantics; stream concurrently with bounded buffers.

**Acceptance:** Test input, output, error redirection and order-sensitive
`2>&1`, binary data, a producer larger than pipe capacity, early consumer
exit, interactive versus redirected output, cancellation and repeated
commands without disposed-stream errors.

## Observed on Windows 11 (10.0.26200.10251)

From `tests/windows/open-questions-2.cmd` (groups 13 and 14, details in
[11-windows-11-observations-round-2.md](11-windows-11-observations-round-2.md)):

- `echo x | echo y` prints `y `; `(echo b& echo a) | findstr a` prints `a `;
  `echo a| (set /p v=Prompt:& set v)` prints `Prompt: v=a`, so the right side
  reads the left side's output.
- `echo a | findstr z & echo [!errorlevel!]` and `type nul | findstr a` give
  error level 1 (the level of the last pipeline part).
- Output lines end with CR LF (`0D 0A`) on Windows; `echo.` writes a blank
  (`20`) before the line end, `echo` alone writes `ECHO is on.`, and a plain
  `set /a` result has no line end. `echo hi > nul`, `type nul` and `title x`
  write nothing.
