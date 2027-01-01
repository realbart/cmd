# MKLINK

**Priority:** User-promoted built-in file command; default target: modern
Windows.

```text
MKLINK link target
MKLINK /D link target
MKLINK /H link target
MKLINK /J link target
```

Creates a native hard link when both names resolve through the session's
virtual filesystem and the target is an existing regular file. The link and
target share native file identity. The link path must not already exist.

`/H` does not need persistent product link metadata because hard links are not
Windows reparse points. File symbolic, directory symbolic and junction forms
are Linux symbolic links. Their product type and original Windows target are
stored under `~/.bat/links/<host>` and bound to the link's device, inode and
change-time identity. If persistence or identity validation fails after
creation, MKLINK reports the partial result explicitly and never claims full
success.

Host volume restrictions apply and `EXDEV` is reported as a command failure.

**Acceptance:** A disposable test creates `/H`, verifies byte identity and
native hard-link identity, refuses an existing destination, rejects unsupported
link kinds, creates `/D` and `/J` native symlinks with durable records, and
checks command-owned help through `MKLINK /?` and `HELP MKLINK`.

[Microsoft MKLINK reference](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/mklink)
