# Nested interpreters

**Result:** `cmd` or `command` started inside the product is the product's own
interpreter in a new process. The command file asks `bat` to start itself; see
the [module contract](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md#division-of-work-and-module-contract).
It behaves like Windows:

- it gets a copy of the environment, the active drive and the current directory
  of every drive;
- its changes do not return to the parent, and `exit` closes only itself;
- it uses the parent's streams, and the parent receives its exit status;
- `subst` mappings and attributes stay shared.

The nested interpreter inherits the parent's current PATH; it does not add
the DOS directory again, including when the parent removed it.

Executing or calling a `.bat`/`.cmd` file starts no new process.

State that a native environment cannot express, such as the directory per drive
and mounts given with `-m`, is handed to a directly started nested interpreter.

## Open decision

A native program started by the interpreter, for example `bash`, may start
`bat` or `cmd` again. Decide whether that imports its environment like a
top-level start, or restores the DOS context of the parent, and how.

**Acceptance:** Nested `cmd /c` and `/k`, `CALL`, and `bat` from a native
child, with redirected and interactive streams: environment and directory
scoping, exit status and the parent remaining usable afterward.
