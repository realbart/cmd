# START and new windows

**Result:** `START` runs a command in a new session, in a new window where
possible, behaving like Windows. Unlike a nested `bat` or `cmd`, it does not
reuse the calling session. Switches such as `/B`, `/WAIT` and `/D` follow the
documented Windows behavior; `/B` needs no new window.

## State of the new session

| State | New session |
|---|---|
| Mounts, `subst` mappings, file attributes such as hidden and system | Shared through the daemon; later changes are visible to all sessions |
| Active drive, current directory of every drive, environment | Copied at the moment of `START`; later changes on either side stay local |
| Batch call stack, `SETLOCAL` stack, echo state | Not inherited |

## Choosing the terminal

The `bat` client of the calling session opens the window, because it has the
user's real terminal, process tree and graphical environment. The daemon's
environment may be stale. Take the first that works:

1. The terminal or multiplexer the client runs in, found by walking up the
   process tree and matching known terminals (environment variables of a
   terminal may help). Inside `tmux` or `screen`, open a new window there.
2. The terminal configured as default, for example KDE's
   `TerminalApplication`, `xdg-terminal-exec` or `x-terminal-emulator`.
3. In a graphical environment, any known terminal that is installed.
4. A new screen.

On Windows, create the process with a new console and leave the choice of
terminal to the operating system.

The new window starts a `bat` client that attaches to the prepared session
with a single-use token. It must not depend on inheriting environment
variables, since some terminals are started by an existing server process.
If a window cannot be opened, try the next choice.

## Without a graphical environment

The Windows behavior is simulated in text mode too: the new session runs next
to the calling one and the user can switch between them.

Agreed for step 4: `bat` is its own multiplexer. The client provides the screens
and switches between its sessions by a key combination. It does so only when
the earlier steps fail, and it is built last, after the rest of the product.
A new Linux virtual console is normally not available
without elevated rights, which the product must not require.

To redraw a screen after switching, `bat` must keep the screen contents of
each session, which requires interpreting its terminal output. Keep that cost
out of the normal case: with a single screen, output is passed through
unchanged.

## Open decisions

- The list of known terminals and how each opens a window.
- The key combination and appearance of `bat`'s own screens.
- `START` without any terminal, for example from a system service: run the
  session without a window, or report an error.

**Acceptance:** With fake terminal programs in an isolated `PATH`: each step
of the order is chosen when the earlier ones are unavailable or fail. The new
session receives the copied state, later changes are not visible across
sessions, and `subst` and attribute changes are. A token works once. Check
`/WAIT`, `/B` and a headless run.
