# Drive switching (`C:`)

**Priority:** DOS 6.22 interpreter syntax; default target: modern Windows.
**Status:** Partially implemented.

```text
C:
```

## Implemented

- A standalone alphabetic drive name switches to that drive's remembered
  directory.
- A successful switch sets error level 0.

## Still open

- Invalid/nonexistent drive messages and exact streams/status.
- A full remembered-directory matrix across mounted and unmapped drives.
- Interaction with SETLOCAL restoration and `CD /D`.
- A formal tests/reference entry; this is syntax rather than a standalone
  command file, so no `/?` route is expected.
