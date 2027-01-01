import hashlib
import importlib.util
from pathlib import Path
import stat
import sys
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"


def manifest(snapshots):
    return {name: hashlib.sha256(data).hexdigest() for name, data in snapshots.items()}


class StagingTests(unittest.TestCase):
    def setUp(self):
        script = SCRIPTS / "workflow_test_staging.py"
        self.assertTrue(script.is_file(), "verified test staging is not implemented")
        sys.path.insert(0, str(SCRIPTS))
        self.addCleanup(sys.path.remove, str(SCRIPTS))
        spec = importlib.util.spec_from_file_location("workflow_test_staging", script)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.stage = module.stage_tests
        self.temp = tempfile.TemporaryDirectory(prefix="workflow-staging-test-")
        self.addCleanup(self.temp.cleanup)
        self.parent = Path(self.temp.name)
        (self.parent / "keep").write_bytes(b"untouched")

    def test_stages_exact_verified_files_and_cleans_up_only_its_directory(self):
        snapshots = {"tests/one.rs": b"one\0", "tests/nested/two.rs": b"two"}
        with self.stage(self.parent, manifest(snapshots), snapshots) as root:
            self.assertEqual(root.parent, self.parent)
            self.assertEqual(stat.S_IMODE(root.stat().st_mode) & 0o077, 0)
            for name, data in snapshots.items():
                self.assertEqual((root / name).read_bytes(), data)
        self.assertFalse(root.exists())
        self.assertEqual((self.parent / "keep").read_bytes(), b"untouched")

    def test_changed_or_missing_snapshot_is_rejected_before_staging(self):
        accepted = {"tests/one.rs": b"original"}
        for snapshots in ({"tests/one.rs": b"changed"}, {}):
            with self.subTest(snapshots=snapshots), self.assertRaises(ValueError):
                with self.stage(self.parent, manifest(accepted), snapshots):
                    self.fail("unverified snapshots were staged")
            self.assertEqual(sorted(path.name for path in self.parent.iterdir()), ["keep"])

    def test_rejects_escaping_or_ambiguous_identifiers(self):
        for name in (
            "/absolute", "../outside", "tests/../outside", "tests/./case",
            "tests//case", "tests\\case", "C:case", "tests/case\0",
        ):
            snapshots = {name: b"content"}
            with self.subTest(name=name), self.assertRaises(ValueError):
                with self.stage(self.parent, manifest(snapshots), snapshots):
                    self.fail("invalid identifier was staged")
            self.assertEqual(sorted(path.name for path in self.parent.iterdir()), ["keep"])

    def test_conflicting_file_and_directory_are_rejected_without_leaks(self):
        snapshots = {"tests": b"file", "tests/case.rs": b"nested"}
        with self.assertRaises(ValueError):
            with self.stage(self.parent, manifest(snapshots), snapshots):
                self.fail("conflicting paths were staged")
        self.assertEqual(sorted(path.name for path in self.parent.iterdir()), ["keep"])

    def test_cleanup_after_consumer_exception(self):
        snapshots = {"case.py": b"test"}
        with self.assertRaisesRegex(RuntimeError, "consumer failed"):
            with self.stage(self.parent, manifest(snapshots), snapshots) as root:
                raise RuntimeError("consumer failed")
        self.assertFalse(root.exists())
        self.assertEqual((self.parent / "keep").read_bytes(), b"untouched")


if __name__ == "__main__":
    unittest.main()
