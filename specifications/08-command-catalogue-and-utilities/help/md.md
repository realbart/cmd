# MD / MKDIR

**Priority:** DOS 6.22 internal command; default target: modern Windows.
**Status:** Initial intermediate-directory subset.

Create a directory.

```text
MD [drive:]path [...]
MKDIR [drive:]path [...]
```

## Implemented

- One virtual path creates all missing intermediate directories, following
  enabled command extensions on the modern target.
- Multiple explicit paths are processed in command-line order. Quoted paths
  are one operand.
- Case-insensitive existing components are resolved through the shared path
  service.
- Existing files or directories report an error and leave them unchanged.
- `MD /?`, `MKDIR /?` and `HELP MD` share one command-owned page.

## Still open

- Command-extension-disabled behavior.
- Platform-specific permission and name errors.

**Acceptance:** Tests cover nested creation, multiple paths in one command,
drive/relative paths, existing targets, quoted paths and alias/help
equivalence.
