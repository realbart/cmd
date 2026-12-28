# Local access control

**Result:** Start one daemon under each OS user's identity. Authenticate
local peer credentials and reject connections from other users, isolate
session access and enforce the user's filesystem and process privileges.
Do not attempt to hide OS processes from `ps` or equivalent tools.

**Acceptance:** Authorized clients connect; unauthorized access and mutation
are denied in environments where those identities can be tested, including
an explicit attempt to connect to another user's endpoint. No client gains
another user's privileges.
