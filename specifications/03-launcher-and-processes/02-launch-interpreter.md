# Launch the interpreter

**Result:** `bat` is one program with two parts:

| Part | Task |
|---|---|
| launcher | Unix-style options and help; [configuration](../01-contracts-and-platform-scope/05-configuration-file.md) and mounts; [translation](../06-virtual-paths-and-environment/05-environment-import.md) of environment, current directory and `PATH`; terminal setup and restoration; call the interpreter and return its exit status |
| interpreter | parsing, variables, redirection and pipes, batch files, internal commands such as `DIR`, `CD` and `SET`, current directory per drive, `START`; the DOS behavior of both `cmd` and `command` |

The launcher does not start a second process and does not end early: it calls
the interpreter, behind one entry (context in, exit status out), in the same
process. `bat -c "dir"` thus means: build the context, then run the interpreter
as `cmd /c dir` would.

Building the context includes
[finding the DOS directory](../09-memory-packaging-and-compatibility/07-installation-layout.md#finding-the-dos-directory);
without a valid `cmd.exe` there is no interpreter.

External commands, including `cmd.exe` and `command.com`, are
[modules](../08-command-catalogue-and-utilities/11-native-prefixed-modules.md)
loaded by `bat`.

**Acceptance:** The launcher contains no command behavior; the interpreter can
be tested through its entry with a constructed context.
