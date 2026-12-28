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

**Acceptance:** A catalogue-to-doc-to-test audit finds a separate complete
entry for every command marked implemented; help and behavior agree.
Version-inapplicable or unverified material remains labeled as such. Sources
are cited without copying proprietary manuals.
