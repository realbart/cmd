# DOSKEY test findings

Feature: [DOSKEY](doskey.md). Status: **open; blocked on workflow safeguards**.

## F7 history colors

- **Observed, 2027-01-01:** the user's current screenshot shows a highlighted
  selected history row, but unselected rows have no white first-column
  background.
- **Expected:** the user's earlier Windows screenshots and description show a
  white first column for every history row; the selected row has a white
  background and purple text. Terminal palette variations remain unverified.
- **Evidence:** user-provided screenshots and description; the images are not
  stored in this repository. No new automated test was run for this report.
- **Next:** after the required
  [workflow prerequisites](../../02-test-harness-and-platform-foundation/07-unattended-agent-workflow-tasks.md)
  are in place, add a protected red real-PTY regression covering selected and
  unselected rows, selection movement and terminal restoration. Then fix and
  rerun the focused and affected regression tests.

A static screenshot does not establish F7 navigation or terminal restoration.

## F7 list placement

- **Observed, 2027-01-01:** the user reports that the history list appears
  above the command prompt.
- **Expected:** the command prompt remains above the list, both when opening
  F7 and while moving the selection.
- **Existing coverage:** the two F7 real-PTY tests check emitted entries,
  selection and scrollback redraw, but do not assert the final on-screen
  relative position of the prompt and list.
- **Inspection:** after F7 renders the history menu, the escape-key handler
  calls `redraw_at`, which redraws the prompt at the current cursor position.
  Whether this explains every observed case still needs a regression.
- **Next:** once the workflow safeguards exist, add a protected red real-PTY
  regression that checks the visible prompt/list order on opening and after
  navigation; fix and rerun the affected tests.
