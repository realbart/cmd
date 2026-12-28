# Terminal mode changes

**Result:** Support terminal-mode changes by the foreground program.

**Acceptance:** A test program toggles canonical/noncanonical input and echo;
I/O remains correct. On Windows use equivalent applicable console/ConPTY
semantics.
