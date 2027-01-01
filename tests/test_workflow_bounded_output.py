import importlib.util
from pathlib import Path
import subprocess
import sys
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "workflow_bounded_output.py"


class BoundedOutputTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(SCRIPT.is_file(), "bounded output collection is not implemented")
        spec = importlib.util.spec_from_file_location("workflow_bounded_output", SCRIPT)
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def spawn(self, code):
        process = subprocess.Popen(
            [sys.executable, "-c", code],
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        self.addCleanup(self.cleanup_process, process)
        return process

    @staticmethod
    def cleanup_process(process):
        if process.poll() is None:
            process.kill()
        process.wait(timeout=5)
        process.stdout.close()
        process.stderr.close()

    def test_exact_combined_limit_preserves_binary_streams_and_exit_status(self):
        process = self.spawn(
            "import os; os.write(1, b'\\xffab'); os.write(2, b'\\x00c'); os._exit(7)"
        )
        result = self.module.collect_output(process, max_bytes=5, timeout=5)
        self.assertEqual((result.returncode, result.stdout, result.stderr), (7, b"\xffab", b"\x00c"))

    def test_zero_limit_accepts_no_output_but_rejects_one_byte(self):
        silent = self.spawn("pass")
        result = self.module.collect_output(silent, max_bytes=0, timeout=5)
        self.assertEqual((result.stdout, result.stderr), (b"", b""))
        noisy = self.spawn("import os; os.write(1, b'x')")
        with self.assertRaises(self.module.OutputLimitExceeded):
            self.module.collect_output(noisy, max_bytes=0, timeout=5)
        self.assertIsNotNone(noisy.poll())

    def test_over_limit_on_either_stream_kills_and_reaps_only_the_child(self):
        sentinel = self.spawn("import time; time.sleep(20)")
        for descriptor in (1, 2):
            with self.subTest(descriptor=descriptor):
                process = self.spawn(f"import os, time; os.write({descriptor}, b'abcdef'); time.sleep(20)")
                with self.assertRaises(self.module.OutputLimitExceeded) as error:
                    self.module.collect_output(process, max_bytes=5, timeout=5)
                self.assertEqual(len(error.exception.stdout) + len(error.exception.stderr), 5)
                self.assertEqual(
                    error.exception.stdout if descriptor == 1 else error.exception.stderr, b"abcde"
                )
                self.assertIsNotNone(process.poll())
                self.assertIsNone(sentinel.poll())

    def test_streams_share_one_limit(self):
        process = self.spawn("import os; os.write(1, b'abcd'); os.write(2, b'efgh')")
        with self.assertRaises(self.module.OutputLimitExceeded) as error:
            self.module.collect_output(process, max_bytes=7, timeout=5)
        self.assertEqual(len(error.exception.stdout) + len(error.exception.stderr), 7)
        self.assertIsNotNone(process.poll())

    def test_large_stderr_before_stdout_does_not_deadlock(self):
        process = self.spawn(
            "import os; os.write(2, b'e' * 131072); os.write(1, b'o' * 131072)"
        )
        result = self.module.collect_output(process, max_bytes=262144, timeout=5)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout, b"o" * 131072)
        self.assertEqual(result.stderr, b"e" * 131072)

    def test_hung_child_times_out_with_partial_output_and_is_reaped(self):
        sentinel = self.spawn("import time; time.sleep(20)")
        process = self.spawn("import os, time; os.write(1, b'partial'); time.sleep(20)")
        with self.assertRaises(subprocess.TimeoutExpired) as error:
            self.module.collect_output(process, max_bytes=20, timeout=2)
        self.assertEqual(error.exception.output, b"partial")
        self.assertIsNotNone(process.poll())
        self.assertIsNone(sentinel.poll())

    def test_deadline_still_applies_after_both_pipes_close(self):
        process = self.spawn("import os, time; os.close(1); os.close(2); time.sleep(20)")
        with self.assertRaises(subprocess.TimeoutExpired):
            self.module.collect_output(process, max_bytes=20, timeout=2)
        self.assertIsNotNone(process.poll())

    def test_continuous_output_does_not_reset_deadline(self):
        process = self.spawn(
            "import os, time\nwhile True:\n os.write(1, b'x')\n time.sleep(0.05)"
        )
        with self.assertRaises(subprocess.TimeoutExpired) as error:
            self.module.collect_output(process, max_bytes=1000, timeout=1)
        self.assertGreater(len(error.exception.output), 0)
        self.assertIsNotNone(process.poll())

    def test_invalid_limits_are_rejected(self):
        process = self.spawn("import time; time.sleep(20)")
        for max_bytes, timeout in (
            (-1, 1), (True, 1), (1.5, 1), (1, 0), (1, -1), (1, True),
            (1, float("nan")), (1, float("inf")),
        ):
            with self.subTest(max_bytes=max_bytes, timeout=timeout):
                with self.assertRaises((TypeError, ValueError)):
                    self.module.collect_output(process, max_bytes=max_bytes, timeout=timeout)
        self.assertIsNone(process.poll())


if __name__ == "__main__":
    unittest.main()
