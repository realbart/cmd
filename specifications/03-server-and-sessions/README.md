# Major step 3: server and sessions

Implement the daemon endpoint, a separate native session-host process per
interactive client, shared interpreter execution, platform terminal
adapters, concurrent session isolation and lifecycle management. The
[architecture](../04-architecture.md) describes the proposed process split.

## Testable steps

- [Local endpoint](01-local-endpoint.md)
- [Protocol and framing](02-protocol-and-messages.md)
- [Local access control](03-local-access-control.md)
- [Session process](04-session-process.md)
- [Session isolation](05-session-isolation.md)
- [Terminal dimensions](06-terminal-dimensions.md)
- [Terminal input and output](07-terminal-input-and-output.md)
- [Terminal mode changes](08-terminal-mode-changes.md)
- [Mouse input](09-mouse-input.md)
- [Interactive shells](10-interactive-shells.md)
- [Termination and errors](11-termination-and-errors.md)
- [Per-user daemon singleton](12-per-user-singleton.md)
