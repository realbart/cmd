# Major step 4: thin client

The native client detects/starts the daemon, sends the invocation and caller
context, proxies terminal I/O and restores the terminal. It is written in
Rust. The product launcher must be distinguishable from Windows `cmd.exe`.

## Testable steps

- [Detect and start the daemon](01-detect-and-start-server.md)
- [Concurrent client startups](02-concurrent-client-startup.md)
- [Restore the local terminal](03-restore-local-terminal.md)
- [Invocation and redirected streams](04-invocation-and-streams.md)
