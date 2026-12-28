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
