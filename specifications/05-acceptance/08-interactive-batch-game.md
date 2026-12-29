# Interactive batch-game acceptance

Use an original, minimal text-mode maze game written as a batch file as an
end-to-end compatibility workload. A Pac-Man-like batch game is the
motivation, not a requirement to copy a particular game, its source code,
characters or assets. An existing game may also be run as an optional,
user-supplied fixture when its usage permits; record its exact version and
dependencies, and do not assume that it works on every Windows version.

The original fixture must run on a pinned native Windows CMD reference and on
the product, with all prerequisites and supported reference versions recorded.
Differences between DOS 7 and modern CMD are tracked by profile, not hidden.
The fixture must exercise real batch execution, not a special game mode.

## Testable scenario

- Render a small maze, move a player using single-key input, update a score,
  handle an invalid key, and exit on a designated key. Use deterministic
  input, map and game state; avoid sleeps and random values as test oracles.
- Exercise the actual commands and syntax used by the fixture, including
  batch control flow, variable expansion, `ERRORLEVEL`, screen output and
  `CHOICE` input if available in the selected profile. Capture dependencies
  rather than claiming the scenario proves unrelated CMD features.
- Run through a PTY or ConPTY with a controlled terminal size. Feed keys as
  terminal input, not as interpreter API calls. Account for terminal
  capabilities and escape sequences with a screen model where appropriate.
- Compare observable frames, final score, exit status and terminal restoration
  against the pinned Windows reference, normalizing only documented
  platform-specific differences. Capture output and diagnostic traces on
  failure; do not compare timing-dependent animation frames.
- Cover early disconnect and interruption, verify the child exits and terminal
  state is restored, and exercise a subsequent prompt. Bound each read, write,
  process wait and cleanup operation as well as the entire test.
- Run in the Linux, Windows and macOS matrix where PTY/ConPTY support is
  available. Missing platform capabilities must be reported, not silently
  counted as a pass. Manual play is a supplement, not the CI oracle.

**Acceptance:** The deterministic scenario and interruption cases pass on
the stated platforms; failures are reproducible and terminate within the
configured deadlines.
