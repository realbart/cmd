# State files

**Result:** `subst` mappings and file attributes set by the product are visible
to all sessions of the same user.

| State | Owner |
|---|---|
| `subst` mappings, hidden and system attributes | shared files |
| Mounts from configuration and `-m` | each `bat` at start; inherited by nested interpreters and `START` |
| Environment, active drive, current directory per drive, batch state | each interpreter process |

Rules:

- Location: `~/.bat/run/<host-name>/`; `~` is the home directory from the OS
  account database. The directories are owned by the user, mode `0700`, not
  symlinks.
- State lasts until the machine restarts, as `subst` does on Windows. State of
  an earlier boot is ignored.
- A change takes a lock, writes a new file and renames it over the old one.
  Readers check for a change before each use and never see a partial file.
- A file of an unknown format version is reported, not overwritten.
- An account without a usable home directory keeps this state in the process
  and passes it to nested interpreters only.

**Acceptance:** Two sessions see each other's changes; concurrent writers lose
none; a killed writer leaves a readable file and no stuck lock; another user
cannot read or change the state; state of an earlier boot is not used.
