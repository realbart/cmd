# Hardware and destructive operations

**Result:** Inventory disk, boot, device, memory-resident, network and
privileged utilities separately. For each, specify a safe faithful
implementation, an explicitly bounded alternative or a documented
unsupported result. Never silently map destructive DOS operations to host
formatting, partitioning or clock changes.

**Acceptance:** Document exact supported operations, permissions and
limitations. Automated tests use disposable fixtures or disk images and
verify that unsupported or dangerous requests fail visibly without changing
the host.
