# Daemon-removal test findings

Feature: [daemon removal](01-remove-daemon.md).

## 3.1.1 Interactive bash through bat

- **Result:** passed on Linux using the actual `bat` process and a real PTY.
  The test starts interactive bash through bat, sends a command, observes its
  output, exits both shells and compares terminal settings with their original
  state.
- **Baseline:** `bash scripts/test-focused.sh --test terminal terminal_settings_are_restored_after_a_command`
  passed 1 test.
- **Acceptance:** `bash scripts/test-focused.sh --test terminal interactive_bash_restores_terminal`
  passed 1 test on its first run. The behavior already worked: there was no
  red result and no implementation attempt.
- **Regression:** `bash scripts/test-focused.sh --test terminal` passed 43
  tests. Scoped `rustfmt --check` and `git diff --check` passed.
- **Limitations:** native Windows and macOS were not tested. This proves only
  the stated interactive bash case, not all daemon-removal acceptance.

## 3.1.2 Invocation suite

- `bash scripts/test-focused.sh --test invocation` ran 181 tests on Linux:
  180 passed, including direct-child execution, command forms, streams,
  redirection and help/version checks; one failed.
- The failing `dir_s_renders_detailed_sections_for_each_directory` assertion is
  tracked separately in [DIR test findings](../08-command-catalogue-and-utilities/help/dir-test-findings.md).
  Its test contains a hard-coded host path; the actual output was not printed.
- The invocation suite and full daemon-removal acceptance therefore cannot be
  reported as passing. No implementation or test fix was attempted.
- The targeted test was rerun on Linux; failure-only diagnostics in a
  disposable copy show that the actual path follows the container fixture,
  while the expected path is hard-coded to a host. See the DIR findings for
  exact paths. This investigation changes neither the project test nor DIR.
