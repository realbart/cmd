# HELP

**Priority:** DOS 6.22 shell utility; default target: modern Windows. **Status:**
Partially implemented.

Display help for a known command.

```text
HELP command
HELP.EXE command
```

## Implemented infrastructure

- A shared in-process help renderer is available to internal commands' `/?`
  routes.
- Registered help pages currently cover `CALL`, `CD`/`CHDIR`, `COPY`,
  `DEL`/`ERASE`, `DIR`, `ECHO`, `ENDLOCAL`, `EXIT`, `FOR`, `GOTO`, `IF`,
  `MD`/`MKDIR`, `MOVE`, `RD`/`RMDIR`, `REM`, `REN`/`RENAME`, `SET`,
  `SETLOCAL`, `SHIFT` and `TYPE`.
- On Unix, the shipped HELP.EXE file is an external native module. Bare `HELP`
  and `HELP.EXE` resolve through the loader.
- Bare `HELP` lists the currently available internal commands. `HELP command`
  displays the registered page for a known topic.
- For an unknown topic, `HELP topic` and `HELP.EXE topic` write `No help is
  available for this command.` to standard error, produce no standard output,
  and set the command status to 1.

## Still open

- Output paging and terminal/redirect behavior.
- The proof ABI currently provides raw arguments, a host help callback and the
  versioned filesystem service. The optional shared argument parser, complete
  streams, cancellation and broader session services remain open.
- Existing internal command pages are host-rendered for compatibility. Future
  external module pages are module-owned; HELP must obtain their registered
  runtime text instead of maintaining a stale host duplicate.

The command-file module work in
`11-native-prefixed-modules.md` remains a prerequisite for a real HELP command
file.

HELP remains external. The Unix proof loads only recognized shipped modules
from the discovered DOS command directory; it must not be folded into builtin
dispatch.

HELP is not an architectural exception: many utility commands are external.
HELP is the selected optional external proof of concept. TREE, WHERE and
DOSKEY remain later candidates; DOSKEY still needs terminal/input services.

**Acceptance:** Each registered command has a byte-identical direct `/?` and
external `HELP` route. Bare HELP lists only available internal commands.
Unknown topics use the documented stream and status behavior.
