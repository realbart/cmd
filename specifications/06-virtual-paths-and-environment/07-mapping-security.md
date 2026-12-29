# Mapping security and identity

**Result:** Mappings and shared state belong to one user. The product runs under
that user's identity, without elevation; a mapping is not a sandbox or access
grant. Account for symlinks, mapping races and ownership of the state files.

**Acceptance:** A two-user test proves separate mapping views, denial of access
to the other user's state and of file-system access not granted by the OS.
Substituted or unsafely owned state files are rejected.
