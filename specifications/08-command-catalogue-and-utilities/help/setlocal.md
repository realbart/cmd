# SETLOCAL / ENDLOCAL

**Priority:** Modern CMD extension; default target: modern Windows. **Status:**
Partially implemented.

Localize environment state while a batch file runs.

```text
SETLOCAL [ENABLEDELAYEDEXPANSION | DISABLEDELAYEDEXPANSION]
ENDLOCAL
```

## Implemented

- Saves variables, the current drive's directory, changed-variable state and
  delayed-expansion state.
- A batch ending or leaving restores its unmatched scopes.
- `ENDLOCAL` only ends a scope owned by the same batch depth.
- Outside a batch both commands have no effect.
- `SETLOCAL /?`, `ENDLOCAL /?`, `HELP SETLOCAL` and `HELP ENDLOCAL` use one
  shared page describing the implemented scope and delayed-expansion behavior.

## Still open

- Invalid option errors and exact status behavior.
- More than one option, duplicate options and `ENABLEEXTENSIONS`/`DISABLEEXTENSIONS`.
- Tests for directories of non-current drives and nested caller/callee scopes.

**Help acceptance:** All four help entry points must return identical bytes and
must not create or end a localization scope.
