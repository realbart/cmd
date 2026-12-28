# Microsoft command-list assessment

Use the complete [Microsoft Windows commands index](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands)
as the ultimate functional target and compatibility inventory, including
listed subcommands.
It describes modern Windows and Windows Server features as well as common
shell commands; it is not a Windows 95 command list.

The index was scanned on 2026-12-28. This is a preliminary scan, not a
completed inventory or individual assessment of every linked command.
Concrete questions arising from the scan are tracked in
[open compatibility decisions](09-open-compatibility-decisions.md).

For each indexed entry, record its source URL, parent/standalone context,
target platform, internal/external classification where applicable,
capability dependencies, requested behavior, Linux mapping proposal,
compatibility risks, decision status and test plan. Distinguish commands
implemented in the product from native executables it can merely launch.
Do not treat the absence of a simple Linux equivalent as evidence that an
entry is out of scope.

## Initial research leads

These are proposals for discussion, not approved behavior or a completed
entry-by-entry assessment:

| Windows feature and example | Linux mismatch | Candidate approach |
|---|---|---|
| Hidden attribute: `ATTRIB`, `DIR` | Dot-prefix convention is not an attribute | Apply the agreed in-memory exception model in [the hidden-attribute spec](../06-virtual-paths-and-environment/08-linux-hidden-attributes.md). |
| ACLs and ownership: `ICACLS`, `TAKEOWN` | Windows SIDs, deny ACEs and inheritance do not map one-to-one to Unix permissions or POSIX ACLs | Investigate representable operations; ask before specifying a lossy mapping, and explicitly reject unsupported operations. |
| Registry and associations: `REG`, `ASSOC`, `FTYPE` | No native Windows registry or identical association model | Ask whether to emulate product-local state and define its lifetime; do not pretend it changes the host registry. |
| NTFS and volumes: `FSUTIL`, `DISKPART`, `FORMAT` | Filesystem capabilities, block devices and privilege models vary | Investigate per subcommand; use explicit errors where unsupported and never silently substitute destructive host operations. |
| Network configuration: `IPCONFIG`, `NETSH` | Linux network and DNS management varies by distribution | Propose read-only mappings first; ask before any operation changing host settings. |
| Windows services, domains and event logs: `SC`, `NETDOM`, `WEVTUTIL` | Windows service control, Active Directory and event logs have no universal Linux equivalent | Record dependencies and propose per-feature adapters or explicit unsupported results; ask where semantics are unclear. |
| Console, code pages and terminal: `MODE`, `CHCP`, `COLOR` | Terminal capabilities and encodings vary | Negotiate capabilities and test actual behavior; ask about compatibility where emulation is lossy. |

## Acceptance

**Acceptance:** The following conditions hold.

- The complete index, including subcommand entries and distinct same-name
  contexts, is inventoried against a recorded source date. Every item has a
  status; unreviewed is not presented as supported.
- Each entry is assessed individually against its command documentation,
  not merely assigned a family-level decision. For ambiguous mappings,
  present concrete alternatives and ask the user before finalizing behavior.
- Preserve separately labeled historical evidence and profiles; current
  Microsoft documentation does not establish historical availability.
- Link each approved behavior to a testable step and record explicit
  differences, errors and platform limitations.
