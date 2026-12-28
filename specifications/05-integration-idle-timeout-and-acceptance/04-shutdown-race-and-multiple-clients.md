# Shutdown race and multiple clients

**Result:** Handle concurrent clients and connections racing the idle deadline.

**Acceptance:** Closing one of several clients does not start the timer; a
connection during shutdown either obtains a usable daemon or receives a
bounded explicit error and contract-defined recovery.
