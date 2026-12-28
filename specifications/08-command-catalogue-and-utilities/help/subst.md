# SUBST

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:** Research draft;
not implemented. Windows 95 help lists `/D`.

Associate a drive letter with a path, list substitutions, or remove one.

```text
SUBST
SUBST drive: path
SUBST drive: /D
```

The product uses a separate shared drive-mapping authority per OS user.
How `SUBST` interacts with that authority, existing mappings, concurrent
sessions, permissions and daemon restart needs an explicit decision; do not
silently assume a per-session or persistent mapping. A mapped directory is
not automatically a block device.

Sources: [DOS-era SUBST](https://www.easydos.com/subst.html),
[modern SUBST](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/subst),
[Windows 95 observations](../windows-95-reference-observations.md).

**Acceptance:** After the mapping policy is decided, bounded tests cover
create, list, remove, collision, shared visibility, restart and permission
failures, plus interaction with destructive volume commands.
