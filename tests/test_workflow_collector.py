import importlib.util
from pathlib import Path
import sys
import unittest


SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"


class CollectorTests(unittest.TestCase):
    def setUp(self):
        script = SCRIPTS / "workflow_test_collector.py"
        self.assertTrue(script.is_file(), "unittest result collector is not implemented")
        sys.path.insert(0, str(SCRIPTS))
        self.addCleanup(sys.path.remove, str(SCRIPTS))
        spec = importlib.util.spec_from_file_location("workflow_test_collector", script)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.collector = module.WorkflowTestResult
        from workflow_test_results import verify_results

        self.verify = verify_results

    def run_cases(self, *cases):
        result = self.collector()
        unittest.TestSuite(cases).run(result)
        return result.records()

    def test_passing_cases_integrate_with_result_checker(self):
        class Cases(unittest.TestCase):
            def test_one(self):
                pass

            def test_two(self):
                pass

        cases = [Cases("test_one"), Cases("test_two")]
        expected = [case.id() for case in cases]
        self.verify(expected, self.run_cases(*cases))

    def test_nonpassing_outcomes_are_not_accepted(self):
        class Cases(unittest.TestCase):
            def test_failure(self):
                self.fail("failure")

            def test_error(self):
                raise RuntimeError("error")

            @unittest.skip("skip")
            def test_skip(self):
                pass

            @unittest.expectedFailure
            def test_expected_failure(self):
                self.fail("expected")

            @unittest.expectedFailure
            def test_unexpected_success(self):
                pass

        for name, status in (
            ("test_failure", "failed"),
            ("test_error", "error"),
            ("test_skip", "skipped"),
            ("test_expected_failure", "expected failure"),
            ("test_unexpected_success", "unexpected success"),
        ):
            case = Cases(name)
            records = self.run_cases(case)
            with self.subTest(case=name):
                self.assertEqual(records, ((case.id(), status),))
                with self.assertRaises(ValueError):
                    self.verify([case.id()], records)

    def test_failed_and_error_subtests_cannot_pass(self):
        class Cases(unittest.TestCase):
            def test_subtests(self):
                with self.subTest("success"):
                    pass
                with self.subTest("failure"):
                    self.fail("failure")
                with self.subTest("error"):
                    raise RuntimeError("error")

        case = Cases("test_subtests")
        records = self.run_cases(case)
        self.assertEqual(len(records), 1)
        with self.assertRaises(ValueError):
            self.verify([case.id()], records)

    def test_duplicate_and_unfinished_cases_cannot_pass(self):
        class Cases(unittest.TestCase):
            def test_one(self):
                pass

        first = Cases("test_one")
        second = Cases("test_one")
        records = self.run_cases(first, second)
        self.assertEqual(len(records), 2)
        with self.assertRaises(ValueError):
            self.verify([first.id()], records)

        result = self.collector()
        result.startTest(first)
        result.stopTest(first)
        with self.assertRaises(ValueError):
            self.verify([first.id()], result.records())

        result = self.collector()
        result.startTest(first)
        result.addSuccess(first)
        with self.assertRaises(ValueError):
            self.verify([first.id()], result.records())
        result.stopTest(first)
        self.verify([first.id()], result.records())

    def test_suite_setup_error_cannot_pass(self):
        class Cases(unittest.TestCase):
            @classmethod
            def setUpClass(cls):
                raise RuntimeError("setup failed")

            def test_one(self):
                pass

        case = Cases("test_one")
        records = self.run_cases(case)
        self.assertTrue(records)
        with self.assertRaises(ValueError):
            self.verify([case.id()], records)


if __name__ == "__main__":
    unittest.main()
