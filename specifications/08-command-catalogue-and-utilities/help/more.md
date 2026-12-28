# MORE

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help returned to the prompt.

Display input a screen at a time and wait for a key before continuing.
The DOS-era reference describes redirected input and pipelines.

```text
MORE < notes.txt
TYPE notes.txt | MORE
```

Screen height, key handling, redirected output, EOF and interruption must be
tested; modern CMD-specific switches are not established by the historical
observation.

Sources: [DOS-era MORE](https://www.easydos.com/more.html),
[modern MORE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/more),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** A bounded terminal test sends input spanning several screens,
continues and interrupts the pager, verifies EOF and checks terminal cleanup.
