# Virtual volume label and serial

## Purpose

Provide deterministic virtual volume metadata for `DIR`, `VOL` and future
commands without pretending that every mapped directory is a physical DOS
volume.

## Unit of identity

The primary identity is the actual volume/filesystem containing the final
resolved native path. A mapping is a route to that volume; it is not by itself
a physical-volume boundary.

- Two drive letters or mount points that resolve to the same filesystem use
  the same native label and serial unless a virtual override is explicitly
  configured for one route.
- A directory mount can cross onto a different native filesystem. `DIR` below
  that mount then uses the target filesystem's identity, just as `DIR
  C:\foo\bar` does when `bar` is a Windows volume mount point.
- A mapped ordinary folder on a volume inherits that volume's identity. Its
  basename is only a generated label fallback; it is not the serial source.
- `SUBST`-style aliases retain the identity of their target volume. Removing
  the alias does not change the target volume identity.
- Explicit virtual overrides are intentionally allowed to make a route
  display a different label/serial. They are overlays, not evidence that the
  underlying volume changed.

## Label selection

Choose the first available value:

1. An explicit product volume-label override for this virtual drive.
2. A platform filesystem or device volume label, when one can be obtained
   without guessing from a GUI application.
3. For a drive-root directory mount, the mapped native directory's final
   component, using its original case.
4. The virtual drive letter, for a root whose native path has no useful
   basename.
5. No label, rendered as “has no label”.

Changing an explicit label affects only the product's displayed/stored virtual
label; it does not rename the mapped directory or write an underlying
filesystem label. A platform-native label change is observed on the next
session or explicit metadata refresh. The generated directory-name label is
not stored: if the directory is renamed or the mount is changed, the label
changes with the mapping. An explicit override survives those native changes
for the configured lifetime.

## Serial selection

The serial is displayed as Windows-style `XXXX-XXXX` from a stable unsigned
32-bit value.

Choose the first unambiguous source:

1. An explicit configured virtual serial for this drive.
2. A platform volume/filesystem serial.
3. A stable partition or filesystem UUID where available. Version 1 takes its
   last 32 bits in canonical big-endian UUID notation. This keeps a visible
   relation with tools that print the full UUID: the serial's eight hex digits
   are the final UUID group.
4. A versioned 32-bit hash of a stable non-UUID actual-volume identity string:

```text
bat-volume-v1\0identity-kind\0complete-stable-volume-id
```

Preferred native identity is, in order: a filesystem UUID, a PARTUUID paired
with its resolved source device, a canonical device/source identity, or
`filesystem type + source string + mount identity` from the platform mount
table. If none of those is available, use the versioned hash of the containing
filesystem's `st_dev` plus the machine boot identity. This last value is only
guaranteed stable for the current boot.

A normal directory mount is still on a containing Linux filesystem, so it
always has an `st_dev` value and therefore always receives a virtual serial.
Network, FUSE, overlay and RAM filesystems may lack a persistent partition
UUID; they receive a synthetic serial through the same final hash step. The
value remains deterministic within its stated lifetime. A display-label or
directory basename alone is never used as the sole serial identity.

The hash algorithm and byte order are fixed in the ABI/spec version and recorded
alongside the virtual serial. Repeated sessions, process restarts and path
spelling changes must yield the same result when the underlying identity is
unchanged. If no stable source exists, report serial as unavailable rather than
generating a random value or a value from process state.

## Mount and device behavior

- Bind-mounts, drive aliases and nested directory mounts on the same device
  share the underlying native label/serial. Their virtual routes can differ
  only through an explicit display override.
- `/dev/disk/by-partuuid/` is an input for discovering a stable device
  identity, not a trusted display name by itself. Resolve symlinks and prefer
  the actual device/filesystem identity.
- - A PARTUUID or filesystem UUID uses the exact final 32-bit UUID word in
  version 1, not a hash. This is deliberately traceable: administrators can
  match the eight serial digits to `blkid`/`/dev/disk/by-uuid` or
  `/dev/disk/by-partuuid`. The byte-group spelling and endianness are fixed in
  version 1. A value lacking canonical UUID form uses the hash fallback.
- Device IDs can change across boots on some systems. Prefer persistent
  UUID/PARTUUID identity when available; record the chosen source in tests and
  diagnostics.
- A real drive discovered on Windows uses the platform serial/label rather
  than a mapped-directory fallback.

On Windows, the platform serial is the value supplied by
`GetVolumeInformation`/`GetVolumeInformationByHandle`, an OS-assigned
volume property written when the volume is formatted. It is distinct from the
manufacturer's physical-disk serial. This abstraction is not limited to FAT or
NTFS; other local providers/filesystems may supply the result, including ReFS.
Where the Windows volume-information API is unsupported, unavailable or
returns no value (for example network/provider cases), use the generic
synthetic fallback so display always has a serial. Record it as synthetic and
document its non-persistent lifetime. `GetVolumePathName` follows junctions
and mounted-folder chains to the volume containing the endpoint, so `DIR` must
resolve the containing volume from the listed path's deepest actual mount.

References:

- [GetVolumeInformationW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationw):
  label, file system and 32-bit volume serial.
- [GetVolumePathNameW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamew):
  resolves the volume root at the endpoint and follows mounted folders/junctions.
- [Mounted Folders](https://learn.microsoft.com/windows/win32/fileio/volume-mount-points):
  one logical path can cross onto FAT, NTFS, ISO-9660 or another volume.

## Acceptance

- Same mapping resolves to the same label/serial across repeated sessions.
- Reordering equivalent path spelling or using `.`/`..` does not change identity.
- Renaming a mapped directory changes a generated label but not an explicit
  label override.
- Changing the mount source changes the fallback serial and, unless overridden,
  label.
- Explicit serial/label overrides suppress fallback changes.
- Two virtual aliases to the same device produce the same native fallback
  label/serial; a nested mount on a different filesystem produces different
  values.
- Two different device identities do not collide in the normal hash test set.
- Missing permissions or unavailable device identity produce explicit
  synthetic metadata with a recorded source and lifetime, not a random value
  or a success-shaped claim that it is a physical disk serial.
- `/dev`, symlinked device names, nested directory mounts, SUBST and real
  Windows drives are covered separately.
