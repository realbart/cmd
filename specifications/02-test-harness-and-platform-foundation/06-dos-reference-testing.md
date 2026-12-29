# DOS reference testing

**Deferred:** For the current implementation phase, use documentation and
additional public research instead. No emulator or reference VM is required.
This step describes optional future differential testing.

Use separate, version-pinned reference environments; a DOS 6.22 result does
not establish Windows 95/MS-DOS 7 or modern Windows CMD behavior.

- The [PCjs MS-DOS 6.22 page](https://www.pcjs.org/software/pcx86/sys/dos/microsoft/6.22/)
  provides a browser-based PC emulator and disk listings. On 2026-12-28 the
  integrated browser loaded its emulator and entered the setup screen; no
  command prompt or command result was verified. Browser automation,
  machine setup and output capture remain to be proven.
- The [PCjs Windows 95 first retail release](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/)
  provides a compact installation in a browser-based PCx86 machine. On
  2026-12-28 a user-provided session was already at its DOS prompt; `VER`
  reported Windows 95 version 4.00.950. Individual browser keyboard events
  successfully entered `VER` and multiple `/?` requests. A synthetic PCjs
  copy event exposed the currently visible text-mode screen without using
  the system clipboard, and a multi-page help prompt was continued with a
  key. See the [reference observations](../08-command-catalogue-and-utilities/windows-95-reference-observations.md).
  This is still not an automated, reproducible test harness: reliable paging,
  prompt detection, complete output capture, clean state, timeout handling,
  licensing for use and availability still need investigation. Record the
  precise mode and installation configuration when collecting future results.
- A local DOSBox-X or PC emulator such as QEMU can run an appropriately
  licensed, real MS-DOS installation in disposable disk images. The
  [DOSBox-X documentation](https://github.com/joncampbell123/dosbox-x/wiki)
  describes DOS and Windows 9x emulation. DOSBox's built-in DOS-like shell
  and FreeDOS are useful additional comparisons, but are not Microsoft's
  MS-DOS 6.22 reference implementation.
- Wine is a Windows compatibility layer, not a substitute for an MS-DOS
  6.22 installation or native Windows CMD. Retain native Windows tests for
  modern CMD, Windows APIs and ConPTY; retain a separate Windows 95/MS-DOS 7
  reference for the historical target.

Record guest version, language, code page, emulator version and configuration.
Keep licensed OS images private and out of the repository. Use disposable
snapshots or isolated images for tests, especially disk operations. Establish
automated input, output and exit-result collection; if screen-only programs
cannot be automated reliably, mark them as manual rather than passing CI.
Apply timeouts to boot, input, output capture, shutdown and cleanup.

The Wine comparison requires exit status 0 by default. A case that
intentionally exits with a nonzero status records that decimal value in a
same-named `.status` file; allowed values are 0–123. Statuses 124 and above
are reserved for timeout or runner failures and always fail the comparison.
Matching output alone is not sufficient.

**Acceptance:** A reproducible, legally supplied DOS reference runs a small
non-destructive batch fixture; results and failures are captured with bounded
timeouts. Comparison identifies the selected reference instead of treating
all DOS and CMD versions as interchangeable.
