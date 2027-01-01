# PROMPT

**Status:** Internal command implemented for the current prompt-code subset.

```text
PROMPT [text]
```

With `text`, replace the session's raw `PROMPT` environment variable. With no
text, restore the default `$P$G` template. The changed value is inherited by
commands launched from the session and is rendered by the next interactive
prompt.

Supported codes are `$A`, `$B`, `$C`, `$E`, `$F`, `$G`, `$L`, `$P`, `$Q`, `$S`,
`$_` and `$$`. Unsupported codes are omitted during rendering until their
semantics are implemented and accepted.

**Acceptance:** Focused invocation tests set, inspect and reset the raw
template; a pseudo-terminal test verifies that the next prompt changes
immediately and that a bare `PROMPT` restores the drive/path form.
