"""Verify caller-supplied test result records without executing tests."""

PASSED = "passed"


def verify_results(expected, records):
    """Require one passing record for every expected test ID."""
    if not isinstance(expected, (list, tuple)) or not expected:
        raise ValueError("expected test IDs must be a nonempty sequence")
    if any(not isinstance(test_id, str) or not test_id for test_id in expected):
        raise ValueError("expected test IDs must be nonempty strings")
    expected_ids = set(expected)
    if len(expected_ids) != len(expected):
        raise ValueError("expected test IDs must be unique")
    if not isinstance(records, (list, tuple)):
        raise ValueError("test results must be a sequence")

    seen = set()
    for record in records:
        if not isinstance(record, (list, tuple)) or len(record) != 2:
            raise ValueError("invalid test result record")
        test_id, status = record
        if not isinstance(test_id, str) or not test_id:
            raise ValueError("result test ID must be a nonempty string")
        if test_id not in expected_ids:
            raise ValueError(f"unexpected test result: {test_id}")
        if test_id in seen:
            raise ValueError(f"duplicate test result: {test_id}")
        if status != PASSED:
            raise ValueError(f"test did not pass: {test_id}")
        seen.add(test_id)
    if seen != expected_ids:
        raise ValueError("expected test results are missing")
