# Reference-based compatibility

**Deferred:** The current phase relies on documentation and additional public
research; reference-machine access is not a prerequisite for implementing a
documented behavior. Keep the following as a possible later validation step.

**Result:** Build a differential test corpus against the pinned Windows 95
reference and a separate modern Windows CMD reference. Store original test
fixtures and normalized expected observations without distributing
proprietary binaries or documentation. Compare output, streams, status,
side effects, encodings and interactive behavior where observable.

**Acceptance:** Automated cases cover grammar, batch control flow, internal
and external commands, switches and errors; every test and subprocess has a
timeout. Intentional deviations are recorded by profile and no unavailable
reference is reported as a passing test.
