import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch


SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"
sys.path.insert(0, str(SCRIPTS))
from workflow_test_staging import stage_tests


PROBE = """
set -eu
test "$(cat /accepted/tests/accepted.txt)" = trusted
if printf changed 2>/dev/null > /accepted/tests/accepted.txt; then exit 11; fi
if touch /accepted/tests/added.txt 2>/dev/null; then exit 12; fi
if rm /accepted/tests/accepted.txt 2>/dev/null; then exit 13; fi
test "$(cat /accepted/tests/accepted.txt)" = trusted
"""


def cleanup_container(cidfile):
    if cidfile.exists():
        container_id = cidfile.read_text().strip()
        if re.fullmatch(r"[0-9a-f]{64}", container_id) is None:
            raise ValueError("invalid container ID in probe cidfile")
        subprocess.run(
            ["podman", "rm", "--force", "--ignore", "--time", "2", container_id],
            capture_output=True, text=True, timeout=10, check=True,
        )


def cleanup_process(process):
    if process.poll() is None:
        process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=5)
        raise


class ReadOnlyMountTests(unittest.TestCase):
    def test_staged_tests_cannot_be_modified_in_container(self):
        snapshots = {"tests/accepted.txt": b"trusted"}
        manifest = {name: hashlib.sha256(data).hexdigest() for name, data in snapshots.items()}
        with tempfile.TemporaryDirectory(prefix="workflow-boundary-") as directory:
            parent = Path(directory)
            cidfile = parent / "probe.cid"
            with stage_tests(parent, manifest, snapshots) as staged:
                try:
                    result = subprocess.run(
                        [
                            "podman", "run", "--rm", "--pull", "never",
                            "--cidfile", str(cidfile), "--timeout", "15",
                            "--network", "none", "--read-only",
                            "--read-only-tmpfs=false",
                            "--tmpfs", "/tmp:rw,nosuid,nodev,size=16m",
                            "--userns=keep-id", "--user", f"{os.getuid()}:{os.getgid()}",
                            "--cap-drop=ALL", "--security-opt=no-new-privileges",
                            "--volume", f"{staged}:/accepted:ro",
                            "--entrypoint", "/bin/sh", "localhost/bat-ai-agent:1",
                            "-c", PROBE,
                        ],
                        capture_output=True, text=True, timeout=25, check=False,
                    )
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertEqual((staged / "tests/accepted.txt").read_bytes(), b"trusted")
                    self.assertFalse((staged / "tests/added.txt").exists())
                finally:
                    cleanup_container(cidfile)

    def test_timeout_removes_container_without_killing_unrelated_process(self):
        sentinel = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            with tempfile.TemporaryDirectory(prefix="workflow-timeout-") as directory:
                cidfile = Path(directory) / "probe.cid"
                try:
                    started = time.monotonic()
                    result = subprocess.run(
                        [
                            "podman", "run", "--pull", "never",
                            "--cidfile", str(cidfile), "--timeout", "1",
                            "--network", "none", "--read-only",
                            "--read-only-tmpfs=false",
                            "--tmpfs", "/tmp:rw,nosuid,nodev,size=16m",
                            "--userns=keep-id", "--user", f"{os.getuid()}:{os.getgid()}",
                            "--cap-drop=ALL", "--security-opt=no-new-privileges",
                            "--entrypoint", "/bin/sh", "localhost/bat-ai-agent:1",
                            "-c", "printf READY; sleep 20",
                        ],
                        capture_output=True, text=True, timeout=15, check=False,
                    )
                    self.assertEqual(result.stdout, "READY", result.stderr)
                    self.assertIn(result.returncode, (137, 143, 255), result.stderr)
                    self.assertGreaterEqual(time.monotonic() - started, 0.5)
                    self.assertIsNone(sentinel.poll(), "unrelated sentinel exited")
                    container_id = cidfile.read_text().strip()
                    self.assertRegex(container_id, r"^[0-9a-f]{64}$")
                    inspection = subprocess.run(
                        [
                            "podman", "inspect", "--format",
                            "{{json .State}}",
                            container_id,
                        ],
                        capture_output=True, text=True, timeout=5, check=True,
                    )
                    state = json.loads(inspection.stdout)
                    self.assertEqual(state["Status"], "exited")
                    self.assertFalse(state["Running"])
                    self.assertFalse(state["OOMKilled"])
                    self.assertEqual(state["Error"], "")
                    self.assertIn(state["ExitCode"], (-1, 137, 143))
                    cleanup_container(cidfile)
                    exists = subprocess.run(
                        ["podman", "container", "exists", container_id],
                        capture_output=True, text=True, timeout=5, check=False,
                    )
                    self.assertEqual(exists.returncode, 1, exists.stderr)
                    self.assertIsNone(sentinel.poll(), "unrelated sentinel exited during cleanup")
                finally:
                    cleanup_container(cidfile)
        finally:
            cleanup_process(sentinel)


class RustHarnessBoundaryTests(unittest.TestCase):
    def test_isolated_candidate_output_cannot_fake_the_selected_rust_test(self):
        from workflow_rust_bridge_fixture import run_probe

        passing, forged, wrong_status, flood = run_probe(cleanup_container)
        self.assertEqual(passing.candidate_status, 7)
        self.assertEqual(passing.harness.returncode, 0, passing.harness.stderr)
        self.assertIn("1 passed", passing.harness.stdout)
        self.assertEqual(forged.candidate_status, 7)
        self.assertNotEqual(forged.harness.returncode, 0)
        self.assertIn("FAILED", forged.harness.stdout)
        self.assertEqual(wrong_status.candidate_status, 0)
        self.assertNotEqual(wrong_status.harness.returncode, 0)
        self.assertIn("FAILED", wrong_status.harness.stdout)
        self.assertEqual(flood.error.limit, 4096)
        self.assertEqual(len(flood.error.stdout) + len(flood.error.stderr), flood.error.limit)
        self.assertNotEqual(flood.harness.returncode, 0)
        self.assertIn("FAILED", flood.harness.stdout)
        self.assertEqual(flood.container_exists.returncode, 1, flood.container_exists.stderr)

    def test_candidate_output_is_bounded_and_its_container_removed(self):
        from workflow_bounded_output import OutputLimitExceeded
        import workflow_rust_bridge_fixture as fixture

        sentinel = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(300)"])
        self.addCleanup(cleanup_process, sentinel)
        with tempfile.TemporaryDirectory(prefix="wf-overflow-") as directory:
            for recover_by_label in (False, True):
                with self.subTest(recover_by_label=recover_by_label):
                    cidfile = Path(directory) / f"candidate-{recover_by_label}.cid"
                    identifiers = []
                    removed = []
                    original_cleanup = fixture.cleanup_created_container

                    def record_cleanup(path):
                        if path.exists():
                            identifiers.append(path.read_text().strip())
                        cleanup_container(path)

                    def remove_cidfile(path, label, cleanup, created_id):
                        if created_id is not None:
                            path.unlink()
                            removed.append(True)
                        recovery_id = None if recover_by_label else created_id
                        try:
                            return original_cleanup(path, label, cleanup, recovery_id)
                        except BaseException:
                            if created_id is not None and not path.exists():
                                path.write_text(created_id)
                            if created_id is not None and path.read_text().strip() == created_id:
                                cleanup(path)
                            raise

                    with patch.object(fixture, "cleanup_created_container", side_effect=remove_cidfile):
                        with self.assertRaises(OutputLimitExceeded) as error:
                            fixture.run_container(
                                cidfile, record_cleanup, [], "python3",
                                ["-c", "import sys, time; sys.stdout.write('x' * 8192); "
                                       "sys.stdout.flush(); time.sleep(20)"], 10,
                            )
                    self.assertEqual(removed, [True])
                    self.assertEqual(error.exception.limit, 4096)
                    self.assertEqual(len(error.exception.stdout) + len(error.exception.stderr), 4096)
                    self.assertEqual(len(identifiers), 1)
                    self.assertRegex(identifiers[0], r"^[0-9a-f]{64}$")
                    exists = subprocess.run(
                        ["podman", "container", "exists", identifiers[0]],
                        capture_output=True, text=True, timeout=5, check=False,
                    )
                    self.assertEqual(exists.returncode, 1, exists.stderr)
                    self.assertIsNone(sentinel.poll(), "unrelated sentinel exited")


if __name__ == "__main__":
    unittest.main(verbosity=2)
