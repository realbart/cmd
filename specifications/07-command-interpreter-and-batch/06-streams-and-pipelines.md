# Streams and pipelines

**Result:** Implement profile-supported redirections and pipelines with
separate byte streams and explicit ownership. Preserve redirection ordering,
append/overwrite, `NUL`, pipe-stage state isolation and reference exit
semantics; stream concurrently with bounded buffers.

**Acceptance:** Test input, output, error redirection and order-sensitive
`2>&1`, binary data, a producer larger than pipe capacity, early consumer
exit, interactive versus redirected output, cancellation and repeated
commands without disposed-stream errors.
