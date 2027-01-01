import importlib.util
from pathlib import Path
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "workflow_test_results.py"


class ResultVerificationTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(SCRIPT.is_file(), "test result verification is not implemented")
        spec = importlib.util.spec_from_file_location("workflow_test_results", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.verify = module.verify_results

    def test_accepts_exactly_one_pass_for_each_expected_test(self):
        self.assertIsNone(self.verify(["alpha", "beta"], [("beta", "passed"), ("alpha", "passed")]))

    def test_rejects_missing_extra_and_duplicate_results(self):
        for records in (
            [("alpha", "passed")],
            [("alpha", "passed"), ("beta", "passed"), ("extra", "passed")],
            [("alpha", "passed"), ("alpha", "passed"), ("beta", "passed")],
        ):
            with self.subTest(records=records), self.assertRaises(ValueError):
                self.verify(["alpha", "beta"], records)

    def test_rejects_nonpassing_and_malformed_results(self):
        for records in (
            [("alpha", "skipped")],
            [("alpha", "failed")],
            [("alpha", "error")],
            [("alpha", "unknown")],
            [("alpha",)],
            [("alpha", None)],
            ["alpha"],
        ):
            with self.subTest(records=records), self.assertRaises(ValueError):
                self.verify(["alpha"], records)

    def test_rejects_empty_duplicate_and_malformed_expectations(self):
        for expected in ([], ["alpha", "alpha"], [""], [None]):
            with self.subTest(expected=expected), self.assertRaises(ValueError):
                self.verify(expected, [("alpha", "passed")])


if __name__ == "__main__":
    unittest.main()
