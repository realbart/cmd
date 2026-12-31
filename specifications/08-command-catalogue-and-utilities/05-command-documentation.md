# Command documentation and help

**Result:** Research every target command on public version-appropriate
sources and, where possible, the pinned reference. Write original per-command
documentation in English and expose it via the relevant `/?` and help
mechanisms. Include complete supported grammar/options, aliases, streams,
status, errors, side effects, compatibility differences, examples, source
URLs and test cases. Explicitly identify unsupported options.

Start writing original help drafts before implementation; see
[command help drafts](help/README.md). A modern-reference draft is not proof
of DOS 6.22 behavior, a transcript of `/?`, or a claim of product support.
Research, documentation updates and implementation of individual behaviors
and flags follow the [unattended command workflow](13-command-flag-workflow.md).

Runtime command help comes from the command that owns the behavior. For
external command modules, the original runtime help text lives beside the
command implementation in the same project/module so syntax, flags and
limitations change atomically. The module exposes that text through the host
help service when `/?` is requested and to the external `HELP` catalogue.
For existing internal commands, the current shared renderer remains the
compatibility source until those commands are migrated; do not duplicate an
internal page into a module-specific location during the same transition.

The target organization is one command declaration per built-in module:
command name/aliases, argument specification, runtime help and implementation
in that module's source area. Command dispatch and the help catalogue consume
the declaration. Until migration is complete, a command may retain the shared
renderer only if its module has a single explicit help registration entry;
the renderer must not independently redefine the command's flags.

This is a required migration, not optional long-term duplication. Every
internal command must ultimately define its own `HELP_TEXT` (or equivalent
command-owned metadata) beside its parser and behavior. The shared help module
may keep only:

- registration/lookup of command help;
- aliases and catalogue ordering;
- forwarding to the external `HELP` utility;
- generic error/status handling.

Move commands one at a time. A command's accepted options test must derive from
the command declaration and assert that every accepted option appears in that
command's help. Do not copy the runtime string into the central renderer as a
second source. This migration is medium priority: after active correctness work
on a command is stable, but before that command grows another large option
surface or is extracted as an external module.

The help catalogue may cache or index command-provided metadata, but the
command module remains the source of truth. `HELP` is not an internal command.
When a module is absent, its command page is unavailable; the catalogue must
not contain a stale separately maintained runtime copy.

Runtime `/?` help is complete about the command's currently accepted parameter
surface. It lists every parameter accepted by the parser. Parameters that the
parser does not accept remain in the command specification as future target
work and are omitted from runtime help. Each accepted entry has one explicit
status:

- **working**: accepted and produces its specified behavior;
- **recognized/open service**: accepted and retained, but a required service is
  not implemented;
- **not accepted yet** is not a runtime-help status. Such parameters are kept
  only in the specification.

Do not hide an accepted option merely because its required service is
unfinished. Keep working behavior and service-blocked accepted options
distinguishable in the runtime page. Future parameters in the specification
must not be presented as accepted runtime syntax.

For partially implemented commands, the command's `help/*.md` entry must keep a
clear **Implemented**, **Unsupported**, and **Still open** division. Runtime
help shows all flags the command parser currently accepts. Each flag is
explicitly labeled as working or recognized-but-blocked by a missing service.
Future-reference flags that the parser does not accept belong only in the
design's still-open section, not the runtime accepted-syntax block. A stale
\"not implemented\" heading is not acceptable once any subset is shipped.

**Acceptance:** A catalogue-to-doc-to-test audit finds a separate complete
entry for every command marked implemented; help and behavior agree. An
external module's runtime help test reads the module's own registered text,
while repository Markdown remains design/reference documentation rather than
the runtime string source. A regression test enumerates the declaration's
accepted flags and requires every one to appear in the command's `/?` output.
Version-inapplicable or unverified material remains labeled as such. Sources
are cited without copying proprietary manuals.
