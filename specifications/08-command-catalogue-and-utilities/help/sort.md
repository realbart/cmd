# SORT

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help lists `/R`; column syntax remains to be
checked on the reference.

Sort lines from an input stream and write the result to an output stream. The
DOS-era reference describes `/R` for reverse order and `/+n` for selecting
the starting column. Locale, code page, collation, column numbering,
long-line limits and stability require Windows 95 verification.

Sources: [DOS-era SORT](https://www.easydos.com/sort.html),
[modern SORT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/sort),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** Bounded pipe and redirected-file tests compare ordering,
reverse and column cases, empty input, encoding boundaries and errors.
