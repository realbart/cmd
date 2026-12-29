# CLI and nested CMD

**Result:** Provide `bat -c command` and `bat -k command`, with Unix-style
options only, and the product `cmd`, started through `bat`, which accepts
`-c`/`-k` and Windows-style `/c`, `/k`;
accept a batch path and arguments with
spaces. Inside the product, `cmd` invokes the product's own interpreter,
not the system interpreter; see
[nested interpreters](08-nested-bat-sessions.md). Document
shell quoting, command-string quoting, supported switches and precedence.

Research the historical `COMMAND.COM` interface and its option conflicts
with modern `cmd.exe` in [COMMAND and CMD](../08-command-catalogue-and-utilities/help/command.md).
Emulate `/P` so `EXIT` cannot close that interpreter, while closing the
terminal still ends it. DOS memory-related switches remain open decisions.

`bat --help` and `-h` explain every supported option and command form.

**Acceptance:** Compare nested and top-level `-c`/`-k`, error propagation,
empty input, quoted paths, metacharacters and command termination against
the selected profile. A probe proves nested `cmd` uses the product interpreter.
