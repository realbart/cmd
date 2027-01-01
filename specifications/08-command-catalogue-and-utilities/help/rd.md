# RD / RMDIR

**Priority:** DOS 6.22 internal command; default target: modern Windows.
**Status:** Initial empty-directory subset.

Remove a directory.

```text
RD [drive:]path [...]
RMDIR [drive:]path [...]
```

## Implemented

- Removes one existing empty directory.
- Processes multiple explicit paths in command-line order; quoted paths are one
  operand.
- Refuses a file, non-empty directory, current directory and symlink target.
- `RD /?`, `RMDIR /?` and `HELP RD` share one command-owned page.

## Still open

- `RD /S` without `/Q` asks once per directory operand before removal. `Y` or
  `YES` confirms; another answer or EOF preserves the tree.
- A negative or EOF answer preserves that operand and processing continues with
  later operands; if any operand is preserved, the command status is 1.
- Exact non-empty/current-directory error text.
- Extension toggling.

**Acceptance:** Tests cover empty removal, multiple paths, non-empty/current
and file refusal, quoted/drive paths and alias/help equivalence.
