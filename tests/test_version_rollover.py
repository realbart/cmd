"""Isolated tests for the version rollover script."""

import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).resolve().parent.parent / "scripts" / "rollover-version.py"
spec = importlib.util.spec_from_file_location("rollover_version", SCRIPT)
rollover_version = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rollover_version)


class VersionRolloverTests(unittest.TestCase):
    def test_rollover_updates_manifest_and_lock_at_utc_midnight(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("")
            manifest = root / "Cargo.toml"
            original = (
                '[package]\nname = "bat"\nversion = "2.16.354"\nedition = "2021"\n'
                '[package.metadata.bat]\nbuild-epoch = 1798502400 # UTC\n'
            )
            manifest.write_text(original)
            subprocess.run(
                ["cargo", "generate-lockfile", "--offline", "--manifest-path", str(manifest)],
                check=True,
                timeout=120,
            )
            epoch = 1798502400
            with self.assertRaisesRegex(ValueError, "has not exceeded"):
                rollover_version.rollover(root, epoch + 65535 * 3600)
            self.assertEqual(manifest.read_text(), original)
            now = epoch + 65538 * 3600
            self.assertEqual(rollover_version.rollover(root, now), "2.16.355")
            data = rollover_version.tomllib.loads(manifest.read_text())
            self.assertEqual(data["package"]["version"], "2.16.355")
            self.assertEqual(data["package"]["metadata"]["bat"]["build-epoch"], now // 86400 * 86400)
            self.assertIn('version = "2.16.355"', (root / "Cargo.lock").read_text())

    def test_rollover_restores_manifest_if_cargo_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "Cargo.toml"
            original = (
                '[package]\nname = "bat"\nversion = "0.1.0"\n'
                '[package.metadata.bat]\nbuild-epoch = 1798502400\n'
            )
            manifest.write_text(original)
            with mock.patch.object(
                rollover_version.subprocess, "run",
                side_effect=subprocess.CalledProcessError(1, "cargo"),
            ):
                with self.assertRaises(subprocess.CalledProcessError):
                    rollover_version.rollover(root, 1798502400 + 65536 * 3600)
            self.assertEqual(manifest.read_text(), original)

    def test_cargo_reports_the_rollover_script_when_expired(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("")
            (root / "Cargo.toml").write_text(
                '[package]\nname = "bat"\nversion = "0.1.0"\nedition = "2021"\n'
                '[package.metadata.bat]\nbuild-epoch = 0\n'
            )
            project = SCRIPT.parent.parent
            for name in ["build.rs", "build_version.rs"]:
                (root / name).write_bytes((project / name).read_bytes())
            result = subprocess.run(
                ["cargo", "build", "--offline", "--target-dir", str(root / "target")],
                cwd=root,
                capture_output=True,
                text=True,
                timeout=120,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("run python3 scripts/rollover-version.py", result.stderr)


if __name__ == "__main__":
    unittest.main()
