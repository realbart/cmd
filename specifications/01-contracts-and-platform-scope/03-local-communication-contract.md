# Local communication contract

**Result:** Define endpoint discovery, peer authentication, transport,
protocol version and frame limits. Specify handshake, invocation arguments,
environment snapshot, terminal bytes, terminal size, control, cancellation,
stream EOF, errors, exit status, mapping updates and backpressure. Distinguish
PTY output from separate redirected stdout/stderr.

**Acceptance:** Invalid, partial, excessive and unsupported messages have
defined bounded error handling; terminal keys, Unicode, control sequences,
mouse negotiation and resize are covered without byte corruption.
