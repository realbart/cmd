"""Collect unittest outcomes; this is not a protected execution boundary."""

import unittest

from workflow_test_results import PASSED

_INCOMPLETE = "incomplete"
_FAILED = "failed"
_ERROR = "error"
_SKIPPED = "skipped"
_EXPECTED_FAILURE = "expected failure"
_UNEXPECTED_SUCCESS = "unexpected success"


class WorkflowTestResult(unittest.TestResult):
    """Record each execution, including suite errors and incomplete tests."""

    def __init__(self):
        super().__init__()
        self._records = []
        self._active = {}

    def startTest(self, test):
        super().startTest(test)
        key = id(test)
        if key in self._active:
            raise ValueError("test execution is already active")
        self._active[key] = len(self._records)
        self._records.append([test.id(), _INCOMPLETE])

    def stopTest(self, test):
        del self._active[id(test)]
        super().stopTest(test)

    def _record(self, test, status):
        parent = getattr(test, "test_case", test)
        index = self._active.get(id(parent))
        if index is None:
            self._records.append([test.id(), status])
        elif status != PASSED or self._records[index][1] == _INCOMPLETE:
            self._records[index][1] = status

    def addSuccess(self, test):
        super().addSuccess(test)
        self._record(test, PASSED)

    def addFailure(self, test, err):
        super().addFailure(test, err)
        self._record(test, _FAILED)

    def addError(self, test, err):
        super().addError(test, err)
        self._record(test, _ERROR)

    def addSkip(self, test, reason):
        super().addSkip(test, reason)
        self._record(test, _SKIPPED)

    def addExpectedFailure(self, test, err):
        super().addExpectedFailure(test, err)
        self._record(test, _EXPECTED_FAILURE)

    def addUnexpectedSuccess(self, test):
        super().addUnexpectedSuccess(test)
        self._record(test, _UNEXPECTED_SUCCESS)

    def addSubTest(self, test, subtest, err):
        super().addSubTest(test, subtest, err)
        if err is not None:
            status = _FAILED if issubclass(err[0], test.failureException) else _ERROR
            self._record(test, status)

    def records(self):
        active = set(self._active.values())
        return tuple(
            (name, _INCOMPLETE if index in active else status)
            for index, (name, status) in enumerate(self._records)
        )
