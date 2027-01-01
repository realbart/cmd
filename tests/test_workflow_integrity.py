import hashlib
import importlib.util
from pathlib import Path
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "workflow_test_integrity.py"
ACCEPTED = {
    "tests/first.py": hashlib.sha256(b"first").hexdigest(),
    "tests/second.py": hashlib.sha256(b"second").hexdigest(),
}
SNAPSHOTS = {"tests/first.py": b"first", "tests/second.py": b"second"}


class SnapshotIntegrityTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(SCRIPT.is_file(), "snapshot integrity checker is not implemented")
        spec = importlib.util.spec_from_file_location("workflow_test_integrity", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.verify = module.verify_snapshots

    def test_accepts_exact_unchanged_snapshots_in_any_order(self):
        snapshots = {"tests/second.py": b"second", "tests/first.py": b"first"}
        self.assertIsNone(self.verify(ACCEPTED, snapshots))

    def test_rejects_changed_missing_or_unexpected_snapshots(self):
        for snapshots in (
            {"tests/first.py": b"changed", "tests/second.py": b"second"},
            {"tests/first.py": b"first"},
            {**SNAPSHOTS, "tests/extra.py": b"extra"},
        ):
            with self.subTest(snapshots=snapshots), self.assertRaises(ValueError):
                self.verify(ACCEPTED, snapshots)

    def test_rejects_malformed_or_empty_manifest(self):
        for manifest, snapshots in (
            ({}, {}),
            ({"": ACCEPTED["tests/first.py"]}, {"": b"first"}),
            ({None: ACCEPTED["tests/first.py"]}, {None: b"first"}),
            ({"tests/first.py": "not-a-digest"}, {"tests/first.py": b"first"}),
            ({"tests/first.py": ACCEPTED["tests/first.py"].upper()}, {"tests/first.py": b"first"}),
            ({"tests/first.py": None}, {"tests/first.py": b"first"}),
            ([("tests/first.py", ACCEPTED["tests/first.py"])], {"tests/first.py": b"first"}),
        ):
            with self.subTest(manifest=manifest), self.assertRaises(ValueError):
                self.verify(manifest, snapshots)

    def test_rejects_nonbytes_or_nonmapping_snapshots(self):
        for snapshots in (
            {"tests/first.py": bytearray(b"first"), "tests/second.py": b"second"},
            {"tests/first.py": "first", "tests/second.py": b"second"},
            list(SNAPSHOTS.items()),
        ):
            with self.subTest(snapshots=snapshots), self.assertRaises(ValueError):
                self.verify(ACCEPTED, snapshots)


if __name__ == "__main__":
    unittest.main()
