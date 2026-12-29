"""Exercise Wine comparison status handling without a Wine installation."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

RUNNER = Path(__file__).resolve().parent.parent / "scripts" / "wine-reference.sh"


class WineComparisonTests(unittest.TestCase):
    def test_comparison_checks_exit_and_timeout(self):
        with tempfile.TemporaryDirectory(prefix="bat-wine-comparison-") as directory:
            root = Path(directory)
            scripts = root / "scripts"
            cases = root / "tests" / "reference"
            bin_dir = root / "bin"
            for path in (scripts, cases, bin_dir):
                path.mkdir(parents=True)
            shutil.copyfile(RUNNER, scripts / RUNNER.name)
            (cases / "example.bat").write_text("@echo off\n")
            (cases / "example.out").write_text("ok\n")
            wine = bin_dir / "wine"
            wine.write_text(
                '#!/bin/sh\n'
                'if [ "$1" = "--version" ]; then echo "fake wine"; exit 0; fi\n'
                'printf "ok\\n"\n'
                'if [ "${FAKE_WINE_HANG:-0}" = 1 ]; then sleep 5; fi\n'
                'exit "${FAKE_WINE_STATUS:-0}"\n'
            )
            server = bin_dir / "wineserver"
            server.write_text("#!/bin/sh\nexit 0\n")
            timeout = bin_dir / "timeout"
            system_timeout = shutil.which("timeout")
            self.assertIsNotNone(system_timeout)
            timeout.write_text(
                f'#!/bin/sh\nshift\nexec "{system_timeout}" --kill-after=1s 0.5s "$@"\n'
            )
            for executable in (wine, server, timeout):
                executable.chmod(0o755)
            env = dict(os.environ, PATH=f"{bin_dir}:{os.environ['PATH']}")

            def compare(**extra):
                return subprocess.run(
                    ["bash", str(scripts / RUNNER.name)],
                    env=dict(env, **extra),
                    capture_output=True,
                    text=True,
                    timeout=15,
                    check=False,
                )

            with self.subTest("success"):
                self.assertEqual(compare().returncode, 0)
            with self.subTest("unexpected failure"):
                self.assertNotEqual(compare(FAKE_WINE_STATUS="7").returncode, 0)
            with self.subTest("timeout"):
                self.assertNotEqual(compare(FAKE_WINE_HANG="1").returncode, 0)
            (cases / "example.status").write_text("7\n")
            with self.subTest("expected nonzero"):
                self.assertEqual(compare(FAKE_WINE_STATUS="7").returncode, 0)
            (cases / "example.status").write_text("124\n")
            with self.subTest("reserved status"):
                self.assertNotEqual(compare(FAKE_WINE_STATUS="124").returncode, 0)
            (cases / "example.status").write_text("garbage\n")
            with self.subTest("invalid status"):
                self.assertNotEqual(compare().returncode, 0)


if __name__ == "__main__":
    unittest.main()
