# SET

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented.

Set, list or remove environment variables.

```text
SET [prefix]
SET name=value
SET "name=value"
SET name=
```

## Implemented

- Names are case-insensitive; values are preserved byte-for-byte.
- `SET name=value` defines or replaces; an empty value removes the variable.
- Quoted assignment removes the outer quotes.
- `SET` lists variables; `SET prefix` lists matching names.
- Inherited empty variables remain defined until explicitly removed.
- Successful SET preserves error level.

## Unsupported for now

- `SET /A` arithmetic and all of its error levels.
- `SET /P` interactive input.

## Still open

- Exact variable-list sorting/casing and trailing-space compatibility.
- `/A` and `/P` grammar, streams, status and side effects.
- Consolidated command tests for quoted names, invalid assignments and missing
  variables.

Runtime `SET /?` uses the shared help renderer. `HELP SET` and `HELP.EXE SET`
produce the same bytes.
