# Open Windows-to-host compatibility decisions

These are proposals, not approved behavior. Ask the user before resolving
them; record the chosen scope, lifetime, platform differences and acceptance
tests. The Microsoft index was scanned on 2026-12-28, but its entries and
individual command documentation have **not** all been assessed. Examples
below are decision leads, not a support inventory.

1. **Case collisions:** the lookup rule is decided, see
   [names that differ only in case](../06-virtual-paths-and-environment/04-filesystem-compatibility.md#names-that-differ-only-in-case).
   Still open: enumeration, creation, Unicode comparison and races.
2. **Hidden attributes and filesystem identity:** The agreed in-memory
   exceptions are described in [Linux hidden attributes](../06-virtual-paths-and-environment/08-linux-hidden-attributes.md).
   Decide whether external renames lose path-based exceptions or best-effort
   filesystem-identity tracking should be used, including hard links,
   deletion and replacement.
3. **`ASSOC`, `FTYPE` and `REG`:** Linux has no Windows registry. Proposal:
   implement product-local state only, clearly separate from host file
   associations; decide whether it survives a machine restart and whether
   registry emulation is in scope. Windows registry views, types, permissions
   and native effects cannot be assumed equivalent.
4. **Permissions and ownership (`ICACLS`, `TAKEOWN`):** Windows security
   descriptors are not equivalent to Unix mode bits or POSIX ACLs. Proposal:
   implement only operations whose effects can be represented faithfully and
   fail explicitly for the remainder; do not report simulated permissions as
   real host protection.
5. **Machine administration (`IPCONFIG`, `NETSH`, `SC`, `SHUTDOWN`):**
   Linux and macOS have multiple network and service managers. Proposal:
   implement observable read-only operations where possible; require an
   explicit platform backend and appropriate privileges for real changes,
   and return a clear unsupported result otherwise. Decide whether product
   commands should ever modify the host.
6. **Disk and volume commands (`FORMAT`, `DISKPART`, `FSUTIL`):** A virtual
   drive mapped to a directory is not a block device. Proposal: never
   reinterpret a directory mapping as permission to format a host disk;
   consider explicitly provisioned disk images and fail clearly for
   unsupported operations. Decide whether real devices are in scope.
7. **Code pages and text (`CHCP`, `TYPE`, `FIND`, `SORT`):** A Unix terminal
   commonly uses UTF-8 while DOS/Windows scripts can use legacy encodings.
   Proposal: define separate batch-file, console and redirected-stream
   encodings, with explicit defaults and conversion errors; investigate OEM
   code pages and `CHCP` using version-appropriate documentation before
   deciding.
8. **Native Windows:** Decide for each external command whether the product
   uses its own implementation or can delegate to the native Windows tool;
   internal commands remain product implementations. Delegation can change
   output, version, permissions and filesystem behavior.
9. **Windows devices and names:** `CON`, `NUL`, reserved names, trailing
   dots/spaces, UNC paths and per-drive working directories differ across
   systems. Decide which are emulated and how unrepresentable or ambiguous
   names fail; never silently redirect to a different file. The Linux link
   mapping and its persistent metadata are specified under
   [filesystem compatibility](../06-virtual-paths-and-environment/04-filesystem-compatibility.md#linux-links-in-the-windows-view);
   command-specific behavior and virtual-volume identity still need evidence.
   The required WSL-path support is described under
   [virtual path resolution](../06-virtual-paths-and-environment/03-virtual-path-resolution.md#wsl-paths-and-unc-names);
   its configuration and general UNC behavior remain open.
10. **Real executables:** Decide how Windows `.exe` and `.com` binaries
    encountered on Linux/macOS are handled. Proposal: do not claim native
    execution; report a clear error unless an explicitly configured
    compatible runtime is available. This is separate from batch execution
    and product-managed external command files.

Research starting points: the Microsoft command index linked in
[the assessment](08-microsoft-command-list.md),
[ASSOC](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/assoc),
[CHCP](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/chcp),
[IPCONFIG](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/ipconfig),
[FORMAT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/format),
and [FSUTIL hardlink](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-hardlink).

**Acceptance:** Each decision has a documented user-approved outcome or is
explicitly open; approved behavior is linked to focused, timeout-bounded tests
and is not misrepresented as implementation already delivered.
