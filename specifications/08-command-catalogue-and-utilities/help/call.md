# CALL

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help returned to the prompt, but its complete
grammar and behavior have not been independently tested.

Run another batch file and resume the caller afterward. Pass arguments to
the called file; keep its positional parameters separate from the caller's.

```text
CALL [drive:][path]batch-file [arguments]
```

In the modern CMD reference, `CALL :label`, argument modifiers and related
extensions are separately documented. Do not assume they work in Windows 95.
The relationship between nested calls, redirection, expansion, a missing
target and exit status needs further documentation research and tests.

Sources: [DOS-era CALL](https://www.easydos.com/call.html),
[modern CALL](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/call),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Timeout-bounded batch tests cover nested calls, arguments,
return to the next line, missing targets and the reference's actual error
behavior. Interactive behavior and recursion limits are tested separately.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 8), using a batch
file `cl.bat` with `call :sub a b`, `call :nope`, `call :sub2 "x y"`.

- In the called label `%0` is `:sub`, `%1` and `%2` are `a` and `b`, and
  `%~f0` is still the full path of the batch file.
- `exit /b 3` in the routine returns to the line after the `call` with error
  level 3; `goto :eof` also returns.
- `call :nope` (missing label) prints `The system cannot find the batch label
  specified - nope`, sets error level 1 and **the batch file continues** with
  the next line. (A plain `goto nope` ends the batch file instead; see spec
  07/04.)
- Arguments keep their quotes in `%1` (`"x y"`) and lose them in `%~1`.
- `call` of a batch file via its name and the plain name behave the same when
  the caller is `cmd /c`; the difference (return to the caller) only appears
  inside a batch file.
- Recursion through `call` reached 150 levels without error (round 1).
