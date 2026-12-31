# Compatibility policy and research sources

## Evidence and precedence

The old `bat` plans are design input, not a verified implementation or a
single source of truth. They conflict on default drive (`C:`, `Z:`),
shared mappings, and details of `GOTO`, expansion and `SETLOCAL`.
The current user requirements take precedence: fresh Linux root `A:`, shared
`subst` mappings and no daemon.

The ultimate functional reference is the
[Microsoft Windows Commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands)
and the relevant command pages. Record the source date, applicable Windows
version and per-command evidence. The separate historical baseline is
**Windows 95 / MS-DOS 7**; pin its release, locale and installed components
when using it as a reference. Some utilities depend on hardware, drivers,
privileged system state or a specific filesystem and cannot safely be
implemented by a generic host equivalent.

When behavior has not been measured directly on the target Windows version,
start from the relevant Microsoft Learn command page. Direct, recorded tests
against native Windows override uncertainty or errors in secondary
observations. Wine is useful as a compatibility observation only and must not
replace Microsoft documentation or native Windows evidence.

Within the active command scope, first prioritize commands present in MS-DOS 6.22,
limited initially to their DOS 6.22 arguments, flags and corresponding basic
behaviors. Next prioritize additional commands and flags present in Windows
95, followed by the remaining modern Windows features. Default behavior
follows current Microsoft documentation when applicable; historical
availability establishes priority, not modern semantics. Research historical
items not documented for current Windows separately and use an explicit
compatibility profile when their behavior conflicts with the modern default.

The scope ordering is foundations, an optional single external proof of
concept, then internal commands before the wider external catalogue. The user
will decide later whether external commands should be separate projects. See
[command priorities](08-command-catalogue-and-utilities/README.md); early
modern CMD startup parameters and the optional proof of concept are exceptions
to the historical tier order.

Modern Windows CMD behavior is the default target. In a conflict with DOS or
Windows 95, do not claim that both behaviors are identical: document the
difference and use a separate explicit legacy profile when needed. Research
version-appropriate documentation first. The locally installed
[DOSBox](#dosbox) may be used to check DOS behavior, and [Wine](#wine-cmd) to
settle what the documentation leaves unclear about `cmd.exe`; no step may
require either, and no other emulator or reference machine is set up. Search
for additional public sources when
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

## Local references

Several references exist outside this repository. None is a requirement: the
specifications and Windows behavior lead. A missing reference is not a blocker
as long as the behavior is documented elsewhere.

### Earlier C# implementation

`/home/bart/RiderProjects/bat/` is the user's own earlier work (also
`https://github.com/realbart/bat`). It may be read and translated to Rust.
Especially useful:

| Subject | Files |
|---|---|
| Mapping the host file system to drives | `Context/IFileSystem.cs`, `Context/FileSystem.cs`, `Context/BatPath.cs`, `BatD.Linux/Context/Ux/UxFileSystemAdapter.cs`, `BatD.Windows/Context/Dos/DosFileSystem.cs` |
| Environment variables and path translation | `Context/Files/PathTranslator.cs`, `BatD.Linux/Context/Ux/UxContextAdapter.cs`, `Context/Context.cs` |
| Their expected behavior | `UnitTests/`, `UnitTests.Linux/`, `UnitTests.Windows/` |

The C# version still relies on the daemon `BatD`. **Do not take that over.** It
was only an optimization for .NET, to load the runtime once. In the Rust version
it would add nothing but complexity and problems (see
[history](00-history.md)). When translating code that lives in `BatD*` or goes
through the daemon, keep the behavior and drop the client/server split, its
protocol and the relaying of input and output. Other .NET specifics do not apply
either, and where the C# version differs from these specifications, the
specifications lead.

### FreeDOS

`https://gitlab.com/FreeDOS` holds a reference implementation of DOS. The
command interpreter is `FreeDOS/base/freecom`; external commands have their own
repository, mostly `FreeDOS/base/<command>`. Local clones live in
`/home/bart/references/freedos/<name>`; `freecom` is there (its sources are in
`SOURCE/FREECOM/`, with internal commands in `cmd/` and the interpreter in
`shell/`). Clone others when needed, if there is network access:

```sh
git clone --depth 1 https://gitlab.com/FreeDOS/base/<name>.git \
  /home/bart/references/freedos/<name>
```

FreeDOS is mostly GPL-licensed. Study behavior, but do not copy or translate its
code, help texts or messages into this project, and keep the clones outside the
repository. It shows DOS behavior, not Windows `cmd.exe` behavior: record what
is learned from it as FreeDOS evidence, and let current Microsoft documentation
win where they differ.

### DOSBox

`/usr/bin/dosbox` (0.74-3, reports DOS 5.00) runs without a window. Mount a
temporary directory, redirect the output to a file there and read it
afterwards:

```sh
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy timeout 60 dosbox \
  -c "mount c $dir" -c "c:" -c "ver > VER.TXT" -c "exit"
```

Its built-in shell and commands are DOSBox's own imitation, not MS-DOS, so they
are weak evidence. Real DOS programs can run in it, when legally obtained; do
not copy them into the repository. It says nothing about `cmd.exe` syntax: `&`,
for instance, is ordinary text to its shell. Record what is learned as DOSBox
evidence, naming the program that was run.

### Wine cmd

`wine cmd` may be used as a reference when the specifications, including
Microsoft's online documentation, do not make a behavior clear. It is a
reimplementation, not Windows: record what is learned as Wine evidence with its
version, and let documentation or a real `cmd.exe` win where they differ. Use a
temporary prefix, so the user's own Wine setup is not touched:

```sh
WINEPREFIX="$dir/prefix" WINEDEBUG=-all DISPLAY= WAYLAND_DISPLAY= \
  timeout 150 wine cmd /c "echo a & echo b" </dev/null
```

Wine is LGPL-licensed. As with FreeDOS, observe behavior only; do not copy its
code or texts.

`scripts/wine-reference.sh FILE.bat` does this for a batch file.

## Recorded behavior

Behavior taken from any external source is recorded as input and expected output
in a test, so that it can be checked again later.

`cmd.exe` behavior is recorded in `tests/reference/`:

- `NAME.bat` prints one numbered line per case. A `rem Source:` line says where
  the expectation comes from and whether real Windows has verified it.
- `NAME.out` holds the expected output. Where a source differs from what is
  expected of Windows, the expectation wins and a `rem` line says so.

The same files are used three ways:

| Check | Command |
| --- | --- |
| bat | `tests/reference.rs`, part of `scripts/test.sh` |
| wine | `scripts/wine-reference.sh` |
| real Windows | `tests\reference\verify.cmd` |

`scripts/test-reference-runner.py`, also run by `scripts/test.sh`, checks the
Windows verifier with an isolated Wine prefix and private temporary directory.
It skips when Wine is unavailable; this does not replace a real Windows check.

When Windows differs, correct `NAME.out`, see the test fail, then correct the
code.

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
- Local prior art: [implementation plan](../../../RiderProjects/bat/IMPLEMENTATION_PLAN.md),
  [architecture](../../../RiderProjects/bat/docs/Architecture.md),
  [execution roadmap](../../../RiderProjects/bat/docs/EXECUTION_ROADMAP.md),
  [unit tests](../../../RiderProjects/bat/docs/UnitTests.md) and every Markdown file under
  [steps](../../../RiderProjects/bat/docs/steps/). These were reviewed as proposals, not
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
