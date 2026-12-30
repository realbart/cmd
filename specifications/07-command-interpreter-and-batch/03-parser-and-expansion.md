# Parser and expansion

**Result:** Specify and implement parsing, quoting, escaping, separators,
groups, variables and expansion timing by compatibility profile. Include
`%VAR%`, batch `%0` through `%9`, `%*`, `%%` and FOR variables; modern
extensions such as `!VAR!` and `%~` modifiers must be identified separately.
Retain sufficient raw syntax to reproduce argument and echo behavior.
Parsed commands retain their input syntax before caret removal, excluding
redirections and carriage returns. Execution still uses the existing
caret-processed text; the retained syntax is not yet used for native argument
translation.
At a command start, one or more `@` prefixes followed by optional blanks and `(`
introduce a group, just as `(` does without the prefixes. The prefixes are not
part of the parsed group; `@` elsewhere remains command text.

**Acceptance:** Documentation-based tests cover quoted metacharacters,
empty and undefined variables, expansion inside blocks, delayed expansion,
nested FOR and malformed input. Differential reference-system testing is
deferred. Do not assume the old plan's uniform pre-parse expansion rule is
correct for every context.
