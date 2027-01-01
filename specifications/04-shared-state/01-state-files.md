# State files

**Result:** `subst` mappings and file attributes set by the product are visible
to all sessions of the same user.

| State | Owner |
|---|---|
| `subst` mappings, hidden and system attributes | shared files |
| Product-created link types and Windows targets | persistent per-user, per-host shared state |
| Submitted DOSKEY command history | persistent per-user, per-host shared state |
| Mounts from configuration and `-m` | each `bat` at start; inherited by nested interpreters and `START` |
| Environment, active drive, current directory per drive, batch state | each interpreter process |

Rules:

- Scope of protection (user decision, 2026-12-30): state is protected against
  other users. Changes made on purpose to the state directory while Bat uses
  it, by processes of the same user or of root, are out of scope. Bat must not
  crash on what it finds there. Existing checks and their tests stay; no
  further hardening against such changes is required.
- Location: `~/.bat/run/<host-name>/`; `~` is the home directory from the OS
  account database. The directories are owned by the user, mode `0700`, not
  symlinks.
- `subst` and attribute state lasts until the machine restarts, as `subst` does
  on Windows. State of an earlier boot is ignored. Product-created link
  metadata is the exception: it persists across restarts under
  `~/.bat/links/<host-name>/`, with the same ownership, permissions and
  no-symlink requirements. DOSKEY history persists under
  `~/.bat/history/<host-name>/` with the same protection and atomic update
  rules. Its identity and failure rules are specified under
  [Linux links](../06-virtual-paths-and-environment/04-filesystem-compatibility.md#persistent-link-metadata).
- The current Linux state-file prototype keeps each boot's files in a separate
  `boot-<boot-id>` subdirectory. It does not delete older directories. A
  pre-existing legacy or unrecognized entry directly in the host directory
  blocks access with an explicit error; no automatic migration or cleanup is
  implemented. If a temporary filename already exists, a writer tries other
  names a bounded number of times without deleting the existing file.
- A change takes a lock, writes a new file and renames it over the old one.
  Readers check for a change before each use and never see a partial file.
- The Unix prototype rejects a lock file that has multiple hard links or has
  already been unlinked. It changes lock-file permissions through the opened
  file, not by resolving the pathname again.
- When restricting an existing state directory, the Unix prototype opens it
  without following the final symlink, checks its identity and owner, and
  changes permissions on that pinned directory. On Linux, if the directory
  cannot be opened for reading, it uses an `O_PATH` descriptor and a verified
  procfs descriptor entry to repair permissions; unavailable procfs is an
  explicit error. On other Unix hosts an owned directory without read
  permission can now be rejected even though pathname-based chmod previously
  repaired it; a safe equivalent is not implemented or verified. A replaced
  final path is rejected. Ancestor-directory races are not thereby resolved.
  The Linux race regressions compile a temporary interposer with `cc` and
  require dynamic interposition and procfs.
- An open store retains a handle to its original lock and refuses a later
  transaction if the lock is missing or a different file appears at its path.
  It does not recreate a missing lock or change a replacement's permissions.
  After acquiring the lock it checks the open file and current path again, so
  replacement while waiting is reported before accessing the state. This does
  not resolve replacement after that check, directory races, or a newly opened
  store accepting a replacement lock.
- An open store also retains a handle to its boot directory and compares it
  with the final directory path before and after acquiring the lock. A missing,
  replaced or symlinked final boot-directory path causes an error. State-file
  reads, temporary creation, replacement and directory sync use that pinned
  directory rather than the pathname. The directory is checked before and
  after a write; if replacement is noticed after the rename, the error says
  the original directory was committed. A failed pre-commit write leaves its
  temporary file in the original directory and reports its name rather than
  risk deleting a substituted entry. These checks do not pin ancestor
  directories or eliminate races involving lock or individual file entries;
  see the scope of protection above.
- The lock protects a state-file transaction, not the lifetime of an operation
  using a mapped drive. In particular, do not prevent another session from
  removing or changing a `subst` mapping merely because a copy is running.
  The resulting behavior of an ongoing copy requires Windows reference tests;
  do not assume it or let a conflicting change crash Bat.
- A file of an unknown format version is reported, not overwritten.
- An account without a usable home directory keeps boot-scoped state in the
  process and passes it to nested interpreters only. It cannot claim durable
  link metadata or create a link whose requested type requires such metadata.

**Acceptance:** Two sessions see each other's changes; concurrent writers lose
none; a killed writer leaves a readable file and no stuck lock; another user
cannot read or change the state. Boot-scoped state from an earlier boot is not
used; verified link metadata survives restart.
