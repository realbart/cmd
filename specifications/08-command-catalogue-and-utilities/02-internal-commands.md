# Internal command families

**Result:** Implement all internal commands identified by the pinned target
inside the product interpreter. Preserve aliases and profile-specific semantics.
Cover filesystem operations, environment/prompt, display and control flow.
Do not delegate a built-in to a host shell or external executable.

**Acceptance:** For each inventoried built-in, per-command tests cover
documented syntax, switches, errors, side effects, batch and interactive
contexts where applicable. An absent similarly named disk file does not
disable a built-in, and unrelated binaries cannot override it.
