# COMMAND and CMD

## Scope and evidence

Modern CMD startup parameters are an early priority; other command behavior
follows the active scope and historical tiers. The default functional target is modern
Windows behavior where documented; historical behavior is separate.
The product's `cmd` remains its own interpreter;
the Windows 95 reference instead uses `COMMAND.COM`. This document separates
the historical processor, the product interface and modern Windows `cmd.exe`.
No implementation is implied.

On 2026-12-28, in the shared
[PCjs Windows 95 4.00.950 compact installation](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/):

- `cmd /?` produced a command-not-found response in the current session.
  This does not prove that `cmd.exe` is absent from every Windows 95
  installation or directory.
- `command /?` displayed help and returned to the prompt. The option
  descriptions below are original summaries of that screen, not a transcript.
- `command /c echo PCECHOTEST` displayed the marker and returned to a
  prompt. No comprehensive `/C`, `/K`, argument or exit-status behavior
  has been verified.

The guest was in the user-selected DOS mode. Locale, code page, exact
environment and installed optional components were not independently pinned.

## Windows 95 COMMAND reference

`COMMAND.COM` starts a command-processor instance. It can execute a command
and return, or execute a command and continue running. The observed help
describes optional path and device operands as well as these switches:

| Switch | Meaning described by the Windows 95 help | Evidence and product implications |
|---|---|---|
| `/E:n` | Select the initial environment allocation; the screen gives a range of 256–32,768 bytes. | Numeric boundaries, rounding, inheritance and overflow require tests. |
| `/L:n` | Set an internal buffer length; the screen gives 128–1,024 and requires `/P`. | A historical memory-allocation setting has no automatic native-host equivalent. Determine whether compatibility needs a behavioral limit. |
| `/U:n` | Set an input-buffer length; the screen gives 128–255 and requires `/P`. | This is **not** modern CMD's Unicode-output `/U`. Verify units, parsing and actual limits. |
| `/P` | Make the new interpreter permanent; the screen says `EXIT` cannot terminate it. | Emulate this behavior as specified below. |
| `/MSG` | Retain error messages in memory; requires `/P`. | Resident DOS message storage is not directly applicable to the native host. |
| `/LOW` | Keep resident interpreter data in low memory. | DOS conventional-memory placement has no direct native-host equivalent. |
| `/Y` | Step through a batch program specified with `/C` or `/K`. | Verify prompt sequence, default responses and interruption on the reference. |
| `/C` | Execute the supplied command and return. | A simple echo case was observed; quoting, status and resource cleanup remain to be tested. |
| `/K` | Execute the supplied command and continue running. | The help describes this; interactive behavior has not yet been independently tested. |

These are help-screen observations, not proof of actual limits or every
accepted form. In particular, avoid assuming option ordering, exact numeric
handling, DOS 6.22 equivalence or implicit behavior without tests. The
[DOS-era COMMAND reference](https://www.easydos.com/command.html) is a
secondary research source; it is not proof of the Windows 95 defaults.

## Product interface

Already requested:

- Host invocations `cmd -c ...`, `cmd -k ...`, and Windows-style `/c` and
  `/k`; `/C` executes and exits, `/K` executes and then remains interactive.
- The product's `cmd` inside its prompt launches its own interpreter
  context, not the OS's `cmd.exe`.
- A new `bat` invocation inherits the caller's environment, with the
  specified path translations. Shared mappings and per-session state retain
  their existing contracts.

Research how a Windows 95-compatible `COMMAND` invocation resolves to the
product while respecting the requirement that historical external commands
exist as files. Do not silently delegate to the host's interpreter. Decide
per switch how to implement a meaningful equivalent or report it unsupported;
do not claim a DOS-specific memory setting is honored if it has no effect.
In particular, `/U` is profile-dependent and must not silently mean both
input-buffer sizing and modern Unicode output.

### Agreed `/P` behavior

Emulate a permanent interpreter: `EXIT` cannot close an interpreter started
with `/P`. Closing the terminal still ends that interpreter. This decision does not
yet specify `/P` interactions with `/C`, `/K`, batch control flow or nested
interpreters; verify those against version-appropriate documentation before
finalizing them.

## Modern CMD reference

[Microsoft's modern CMD documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd)
describes `/C`, `/K`, `/S`, `/Q`, `/D`, `/A`, `/U`, `/T`, `/E`, `/F` and
`/V`. Their syntax and semantics belong to the modern profile, not to
Windows 95 merely because the same letter appears. For example, modern
`/E:ON|OFF` controls command extensions, while the observed Windows 95
`/E:n` specifies an environment allocation.

The user wants the complete modern startup parameter set early, with meaningful
`bat` equivalents for most settings. Inventory and schedule them as described
in [CLI and nested CMD](../../07-command-interpreter-and-batch/01-cli-and-nested-cmd.md#early-startup-parameter-milestone).
Do not treat this list as proof of completed support or choose conflicting
`bat` short options.

## Open decisions and acceptance

- Decide how the product exposes `COMMAND` and distinguishes historical
  and modern option profiles, including ambiguous `/E` and `/U`.
- Decide how DOS memory-placement switches, device operands and historical
  size limits map to the product. Explicit unsupported errors
  are preferable to pretending an unimplemented feature succeeded.
- With bounded timeouts, test `/C` and `/K`, empty and invalid arguments,
  quoting and metacharacters, batch paths and arguments, nested environment
  isolation, exit status, interaction with redirection and interrupts, and
  return to the correct parent context.
- Test numeric boundaries, `/P` dependencies, `/Y` stepping, and unsupported
  or profile-specific options separately against documented expectations.
  Include Linux, Windows and macOS product tests. Windows 95 reference
  experiments are deferred and are not a substitute for native platform
  tests.
- Test that `EXIT` leaves a `/P` interpreter usable and that closing the
  terminal ends it. Bound all waits and
  cleanup; do not rely on `EXIT` to clean up a permanent interpreter.
