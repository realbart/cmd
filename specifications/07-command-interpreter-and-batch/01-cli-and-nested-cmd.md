# CLI and nested CMD

**Result:** Provide `bat -c command` and `bat -k command`, with Unix-style
options only, and the product `cmd`, started through `bat`, which accepts
`-c`/`-k` and Windows-style `/c`, `/k`;
accept a batch path and arguments with
spaces. Inside the product, `cmd` invokes the product's own interpreter,
not the system interpreter; see
[nested interpreters](08-nested-bat-sessions.md). Document
shell quoting, command-string quoting, supported switches and precedence.

## Early startup-parameter milestone

The user wants all modern `cmd.exe` startup parameters handled early, and most
of their functionality also available when starting `bat`. Inventory the
complete parameter set against versioned Microsoft documentation, including
`/C`, `/K`, `/S`, `/Q`, `/D`, `/A`, `/U`, `/T`, `/E`, `/F` and `/V`, their
values, interactions and defaults. This is a research target, not a claim that
the list or the implementation is already complete. Schedule each behavior
early after its actual prerequisites and under the required command-flag test
and isolation workflow, including modern options even before the general
historical command tiers.

For each parameter, document its effect in the product `cmd` and decide whether
and how to expose the equivalent on `bat`. Most should have a meaningful `bat`
equivalent; do not claim every option must map identically or silently decide
exceptions. `bat` keeps Unix-style options and its existing `-c`, `-k`,
`-m`, `-h`/`--help` and `-v`/`--version`; do not reinterpret a conflicting
short option (for example `-v`) as a different CMD switch. Design and document
nonconflicting names, value syntax, defaults, precedence and option ordering.
If an equivalence or exception needs a user decision, record it as open and
continue independent work. Do not equate `COMMAND.COM`'s historically different
switches with modern `cmd.exe` switches.

When both entry points support the same setting, apply the same interpreter
semantics and verify defaults, explicit settings and inheritance separately.
Cover invalid and conflicting options, quoting, command strings, streams,
status and supported platforms. An unimplemented or unavailable effect must
be identified or rejected explicitly, not accepted as a no-op. The temporary
startup route may support these settings before the external `cmd.exe` module
loader is complete; it does not count as proof of that loader.

Top-level `-c` and `-k` run command text in Bat's interpreter, not `/bin/sh`.
The first argument is literal command text; extra arguments are appended with
spaces, quoting empty values and values containing whitespace or command
metacharacters. A double quote or line break in an extra argument is rejected
because it cannot be represented safely. An incomplete command at the end of
the supplied text is a syntax error, not a request for more input. After its
command text, `-k` reads standard input in the same session unless the command
ended it with `EXIT`. Use an explicit `sh -c` command when shell syntax is
required.

Research the historical `COMMAND.COM` interface and its option conflicts
with modern `cmd.exe` in [COMMAND and CMD](../08-command-catalogue-and-utilities/help/command.md).
Emulate `/P` so `EXIT` cannot close that interpreter, while closing the
terminal still ends it. DOS memory-related switches remain open decisions.

`bat --help` and `-h` explain every supported option and command form.

**Acceptance:** Compare nested and top-level `-c`/`-k`, error propagation,
empty input, quoted paths, metacharacters and command termination against
the selected profile. A probe proves nested `cmd` uses the product interpreter.
