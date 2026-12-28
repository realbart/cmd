# FOR

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. The Windows 95 help screen has been observed; semantics
still need behavioral verification.

Repeat a command for entries in a set. The DOS-era reference distinguishes a
single `%` in an interactive command from `%%` inside a batch file.

```text
FOR %x IN (set) DO command
FOR %%x IN (set) DO command
```

Sets can include filename patterns. Check literal entries, empty matches,
wildcard expansion, variable case, quoting and nested loops against the
selected Windows 95 reference. Modern CMD's `/D`, `/R`, `/L`, `/F` and
parameter modifiers are separate extensions, not assumed Windows 95 behavior.

Sources: [DOS-era FOR](https://www.easydos.com/for.html),
[modern FOR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/for),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests cover prompt and batch forms, literal and
wildcard sets, substitution, no matches, syntax errors and loop control.
