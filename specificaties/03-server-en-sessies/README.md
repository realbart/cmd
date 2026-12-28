# Major step 3: server and sessions

Implement the daemon endpoint, a separate native session-host process per
interactive client, shared interpreter execution, platform terminal
adapters, concurrent session isolation and lifecycle management. The
[architecture](../04-architecture.md) describes the proposed process split.

## Testable steps

- [Local endpoint](01-lokaal-eindpunt.md)
- [Protocol and framing](02-protocol-en-berichten.md)
- [Local access control](03-lokale-toegangsbeperking.md)
- [Session process](04-sessieproces.md)
- [Session isolation](05-sessie-isolatie.md)
- [Terminal dimensions](06-terminalafmetingen.md)
- [Terminal input and output](07-terminalinvoer-en-uitvoer.md)
- [Terminal mode changes](08-terminalmoduswisselingen.md)
- [Mouse input](09-muisinvoer.md)
- [Interactive shells](10-interactieve-shells.md)
- [Termination and errors](11-beeindiging-en-fouten.md)
- [Per-user daemon singleton](12-per-user-singleton.md)
