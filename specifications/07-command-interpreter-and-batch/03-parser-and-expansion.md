# Parser and expansion

**Result:** Specify and implement parsing, quoting, escaping, separators,
groups, variables and expansion timing by compatibility profile. Include
`%VAR%`, batch `%0` through `%9`, `%*`, `%%` and FOR variables; modern
extensions such as `!VAR!` and `%~` modifiers must be identified separately.
Retain sufficient raw syntax to reproduce argument and echo behavior.

**Acceptance:** Documentation-based tests cover quoted metacharacters,
empty and undefined variables, expansion inside blocks, delayed expansion,
nested FOR and malformed input. Differential reference-system testing is
deferred. Do not assume the old plan's uniform pre-parse expansion rule is
correct for every context.
