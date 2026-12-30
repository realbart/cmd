# Major step 7: command interpreter and batch

Implement the product's interpreter for interactive and batch use, with
modern Windows CMD behavior as the ultimate default. Keep historical DOS and
Windows 95 differences separately labeled and validate each implemented
profile against version-appropriate documentation. Reference-system
experiments are deferred for the current phase.

## Testable steps

- [CLI and nested CMD](01-cli-and-nested-cmd.md)
- [Interactive prompt](02-interactive-prompt.md)
- [Parser and expansion](03-parser-and-expansion.md)
- [Batch execution and flow control](04-batch-and-flow-control.md)
- [Environment and scopes](05-environment-and-scopes.md)
- [Streams and pipelines](06-streams-and-pipelines.md)
- [Program resolution and execution](07-program-resolution.md)
- [Nested interpreters](08-nested-bat-sessions.md)
- [START and new windows](09-start-and-new-window.md)
- [Observed on Windows 11](10-windows-11-observations.md)
- [Observed on Windows 11, round 2](11-windows-11-observations-round-2.md)
