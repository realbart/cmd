# DIR test findings

Feature: [DIR](dir.md). Status: **open; fixture portability fix blocked**.

## Recursive detailed listing in the isolated container

- **Observed, 2027-01-01:** `bash scripts/test-focused.sh --test invocation`
  ran 181 tests on Linux; 180 passed and
  `dir_s_renders_detailed_sections_for_each_directory` failed at
  `output.stdout.contains(root)`.
- **Evidence:** the test hard-codes a host-specific directory in `root`, while
  the isolated test runner uses a container-local Cargo target directory.
  The failing assertion did not print the actual output, so its exact value
  has not been verified. This failure was previously recorded in the
  historical progress archive.
- **Diagnostic, 2027-01-01:** `bash scripts/test-focused.sh --test invocation
  dir_s_renders_detailed_sections_for_each_directory` reproduced the failure.
  A disposable source copy changed only the assertion's failure message and
  ran the same script. It failed at the same condition and printed:
  - expected root: `A:\home\bart\RustroverProjects\cmd\target\tmp\dir-detailed-recursive\root`
  - actual root: `A:\tmp\target\tmp\dir-detailed-recursive\root`
  - actual subdirectory: the actual root followed by `\sub`
  - both `one.txt` and `two.txt` appeared, and stderr was empty.
- **Assessment:** the assertion hard-codes a host path, while the fixture
  uses `CARGO_TARGET_TMPDIR` and the container places it under
  `/tmp/target/tmp`. This explains the observed mismatch; it does not prove
  all DIR behavior correct. The project test and product code were unchanged.
- **Next:** once the protected workflow gate exists, derive the expected
  path from the fixture environment and retain checks for both directory
  sections, ordering and file names. Rerun the invocation suite; do not
  weaken assertions or change DIR behavior without the required safeguards.
