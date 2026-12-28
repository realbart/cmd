# Restore the local terminal

**Result:** Temporarily configure the local terminal when necessary and
restore its original state on exit. This includes modes that programs in the
session switched on in the terminal emulator, such as mouse reporting,
bracketed paste, the alternate screen and a hidden cursor.

**Acceptance:** State after normal exit, connection failure and supported
interrupts matches the pre-client state. A program that enables mouse
reporting and then disappears, including when the daemon is killed, leaves
mouse reporting off.
