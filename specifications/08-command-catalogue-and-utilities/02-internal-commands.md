# Internal command families

**Result:** Implement all internal commands identified by the pinned target
inside the product interpreter. Preserve aliases and profile-specific semantics.
Cover filesystem operations, environment/prompt, display and control flow.
Do not delegate a built-in to a host shell or external executable.

**Acceptance:** For each inventoried built-in, per-command tests cover
documented syntax, switches, errors, side effects, batch and interactive
contexts where applicable. An absent similarly named disk file does not
disable a built-in, and unrelated binaries cannot override it.

## Observed on Windows 11 (10.0.26200.10251)

Messages and error levels of the file and directory built-ins (`md`, `rd`,
`copy`, `move`, `ren`, `del`, `type`), of `path`, `prompt`, `date /t`,
`time /t`, `pushd`, `popd`, `cd` variants, `set` and `set /a` were measured
with `tests/windows/open-questions-2.cmd`; they are recorded in
[../07-command-interpreter-and-batch/11-windows-11-observations-round-2.md](../07-command-interpreter-and-batch/11-windows-11-observations-round-2.md).
Missing arguments for `md`, `rd`, `del`, `copy`, `ren`, `type` print
`The syntax of the command is incorrect.` with level 1. `DIR` has
[its own file](windows-11-dir-observations.md).
