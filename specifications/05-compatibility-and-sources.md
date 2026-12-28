# Compatibility policy and research sources

## Evidence and precedence

The old `bat` plans are design input, not a verified implementation or a
single source of truth. They conflict on default drive (`C:`, `Z:`), daemon
lifetime, shared mappings, and details of `GOTO`, expansion and `SETLOCAL`.
The current user requirements take precedence: fresh Linux root `A:`, shared
daemon mappings and configurable idle shutdown.

The ultimate functional reference is the
[Microsoft Windows Commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands)
and the relevant command pages. Record the source date, applicable Windows
version and per-command evidence. The separate historical baseline is
**Windows 95 / MS-DOS 7**; pin its release, locale and installed components
when using it as a reference. Some utilities depend on hardware, drivers,
privileged system state or a specific filesystem and cannot safely be
implemented by a generic host equivalent.

The first implementation priority is commands present in MS-DOS 6.22,
limited initially to their DOS 6.22 arguments, flags and corresponding basic
behaviors. Next prioritize additional commands and flags present in Windows
95, followed by the remaining modern Windows features. Default behavior
follows current Microsoft documentation when applicable; historical
availability establishes priority, not modern semantics. Research historical
items not documented for current Windows separately and use an explicit
compatibility profile when their behavior conflicts with the modern default.

Modern Windows CMD behavior is the default target. In a conflict with DOS or
Windows 95, do not claim that both behaviors are identical: document the
difference and use a separate explicit legacy profile when needed. For now,
research version-appropriate documentation rather than running emulator or
reference-machine experiments. Search for additional public sources when
needed. Gemini may suggest leads when separately configured, but verify its
claims against the cited documentation; it is not itself a behavioral
reference. Send only public command, option and version information to
external research services, never project code or secrets. If documentation
does not resolve a behavior, mark that behavior blocked.

Native modern Windows `cmd.exe` and legally obtained DOS/Windows 95 systems
remain possible later references; their results are version-specific. Do not
copy proprietary binaries or documentation into this project.

An example of why this matters: the older plans describe interactive
`SETLOCAL` as effective, while current Microsoft documentation says it has no
effect outside batch files. This is a test case and profile decision, not a
resolved fact about DOS 7. Likewise, old suggestions about undefined-variable
expansion, label length and fixed nesting limits require reference validation.

## Sources consulted

- [Microsoft Windows commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands)
  and [CMD syntax](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd):
  current Windows, not proof of Windows 95 behavior.
- [Microsoft SETLOCAL](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/setlocal),
  [FOR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/for),
  [SUBST](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/subst),
  [DIR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/dir),
  [CHOICE](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/choice)
  and [FINDSTR](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/findstr):
  current-command references only.
- [DOS command index](https://www.easydos.com/dosindex.html): historical
  research lead, not a version-pinned Windows 95 inventory. Verify its
  classifications against the target installation and other evidence.
- [PCjs MS-DOS 6.22](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/):
  initial priority subset and DOS 6.22 reference lead; disk contents do not
  by themselves establish internal commands or DOS 7 compatibility.
- [PCjs Windows 95 4.00.950](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/):
  an interactive first-retail Windows 95 reference, observed in DOS mode.
  Record per-command evidence rather than assuming this compact installation
  contains every component or represents every Windows 95 release.
- [Microsoft ConPTY](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session):
  terminal hosting and deadlock considerations.
- [.NET assembly unloadability](https://learn.microsoft.com/en-us/dotnet/standard/assembly/unloadability)
  and [.NET publishing](https://learn.microsoft.com/en-us/dotnet/core/deploying/):
  historical research for the rejected managed-runtime alternative; not
  requirements for the selected Rust implementation.
- Local prior art: [implementation plan](../../bat/IMPLEMENTATION_PLAN.md),
  [architecture](../../bat/docs/Architecture.md),
  [execution roadmap](../../bat/docs/EXECUTION_ROADMAP.md),
  [unit tests](../../bat/docs/UnitTests.md) and every Markdown file under
  [steps](../../bat/docs/steps/). These were reviewed as proposals, not
  adopted wholesale.

Google search was attempted but returned a JavaScript challenge; accessible
public sources were consulted directly instead. Historical command discovery
and per-command research remain acceptance work, not completed research.

## Per-command documentation gate

Before calling a command complete, research a version-appropriate source and
record: names and aliases; internal/external status for the pinned profile;
syntax and every supported option; input/output and encoding; exit/errorlevel
and errors; filesystem, environment and terminal effects; OS privileges;
examples; deliberate differences and source URLs; plus automated tests for
options, invalid input and boundary cases. Write original summaries and link
to sources rather than reproducing copyrighted manuals.
