# CHCP

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help returned to the prompt.

Display or select the active console code page.

```text
CHCP
CHCP number
```

DOS-era documentation describes prepared code pages and device dependencies.
Windows 95 and modern Windows may differ; verify available pages, errors,
input/output encoding and effect on subsequently started programs for each
profile. The Unix terminal encoding and the script's encoding are separate
design questions.

Sources: [DOS-era CHCP](https://www.easydos.com/chcp.html),
[modern CHCP](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/chcp),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded tests check querying, supported and invalid values,
character round trips, subprocess inheritance and terminal restoration.

## Observed on Windows 11 (10.0.26200.10251)

`chcp` without arguments prints `Active code page: 437` on an en-US system
and leaves the error level 0 (recorded with
`tests/windows/open-questions-2.cmd`, group 6).
