"""Verify the command-workflow attempt budget decision."""

import importlib.util
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import threading
import unittest
from concurrent.futures import ThreadPoolExecutor


SCRIPT = Path(__file__).resolve().parent.parent / "scripts" / "workflow_attempt_budget.py"
spec = importlib.util.spec_from_file_location("workflow_attempt_budget", SCRIPT)
budget = importlib.util.module_from_spec(spec)
spec.loader.exec_module(budget)


class AttemptBudgetTests(unittest.TestCase):
    def decision(self):
        decision = getattr(budget, "has_attempt_budget", None)
        self.assertTrue(callable(decision), "attempt budget decision is not implemented")
        return decision

    def test_allows_only_the_first_three_attempts(self):
        decision = self.decision()
        for consumed in (0, 1, 2):
            with self.subTest(consumed=consumed):
                self.assertIs(decision(consumed), True)
        for consumed in (3, 4, 100):
            with self.subTest(consumed=consumed):
                self.assertIs(decision(consumed), False)

    def test_rejects_negative_counts(self):
        with self.assertRaises(ValueError):
            self.decision()(-1)

    def test_rejects_non_integer_counts_including_boolean(self):
        decision = self.decision()
        for count in (True, False, 1.0, "1", None):
            with self.subTest(count=count):
                with self.assertRaises(TypeError):
                    decision(count)


class AttemptTransitionTests(unittest.TestCase):
    def transition(self, name):
        transition = getattr(budget, name, None)
        self.assertTrue(callable(transition), f"{name} is not implemented")
        return transition

    def test_three_failed_attempts_exhaust_the_item(self):
        start = self.transition("start_attempt")
        finish = self.transition("finish_attempt")
        state = (0, "ready")
        for expected in (1, 2, 3):
            state = start(*state)
            self.assertEqual(state, (expected, "running"))
            state = finish(*state, False)
            self.assertEqual(state, (expected, "failed" if expected == 3 else "ready"))
        with self.assertRaises(ValueError):
            start(*state)

    def test_success_and_interruption_cannot_start_another_attempt(self):
        start = self.transition("start_attempt")
        finish = self.transition("finish_attempt")
        running = start(1, "ready")
        with self.assertRaises(ValueError):
            start(*running)
        done = finish(*running, True)
        self.assertEqual(done, (2, "done"))
        with self.assertRaises(ValueError):
            start(*done)

    def test_invalid_start_states_are_rejected(self):
        start = self.transition("start_attempt")
        for count, status in ((3, "ready"), (0, "running"), (2, "blocked"), (-1, "ready")):
            with self.subTest(count=count, status=status):
                with self.assertRaises(ValueError):
                    start(count, status)
        for count in (True, 1.0, "1", None):
            with self.subTest(count=count):
                with self.assertRaises(TypeError):
                    start(count, "ready")

    def test_invalid_results_are_rejected(self):
        finish = self.transition("finish_attempt")
        for count, status in ((0, "running"), (4, "running"), (1, "ready")):
            with self.subTest(count=count, status=status):
                with self.assertRaises(ValueError):
                    finish(count, status, False)
        for result in (1, "yes", None):
            with self.subTest(result=result):
                with self.assertRaises(TypeError):
                    finish(1, "running", result)


class AttemptStoreTests(unittest.TestCase):
    def setUp(self):
        script = SCRIPT.parent / "workflow_attempt_store.py"
        self.assertTrue(script.is_file(), "persistent attempt store is not implemented")
        sys.path.insert(0, str(SCRIPT.parent))
        self.addCleanup(sys.path.remove, str(SCRIPT.parent))
        store_spec = importlib.util.spec_from_file_location("workflow_attempt_store", script)
        store_module = importlib.util.module_from_spec(store_spec)
        store_spec.loader.exec_module(store_module)
        self.store_type = store_module.AttemptStore
        self.temp = tempfile.TemporaryDirectory(prefix="workflow-attempt-store-")
        self.addCleanup(self.temp.cleanup)
        self.path = Path(self.temp.name) / "attempts.db"

    def test_creation_and_opening_never_overwrite_or_reset(self):
        with self.assertRaises(FileNotFoundError):
            self.store_type.open_existing(self.path)
        self.assertFalse(self.path.exists())
        self.path.write_bytes(b"existing data")
        with self.assertRaises(FileExistsError):
            self.store_type.create(self.path)
        self.assertEqual(self.path.read_bytes(), b"existing data")

    def test_three_failed_attempts_survive_reopening(self):
        store = self.store_type.create(self.path)
        store.register("ECHO", "modern")
        store.register("ECHO", "dos")
        for attempt in (1, 2, 3):
            store = self.store_type.open_existing(self.path)
            self.assertEqual(store.start("ECHO", "modern"), (attempt, "running"))
            expected = "failed" if attempt == 3 else "ready"
            self.assertEqual(store.finish("ECHO", "modern", attempt, False), (attempt, expected))
        store = self.store_type.open_existing(self.path)
        with self.assertRaises(ValueError):
            store.start("ECHO", "modern")
        with self.assertRaises(ValueError):
            store.register("ECHO", "modern")
        self.assertEqual(store.get("ECHO", "modern"), (3, "failed"))
        self.assertEqual(store.get("ECHO", "dos"), (0, "ready"))

    def test_concurrent_claim_and_stale_finish(self):
        store = self.store_type.create(self.path)
        store.register("ECHO", "modern")
        barrier = threading.Barrier(2)

        def claim():
            contender = self.store_type.open_existing(self.path)
            barrier.wait(timeout=5)
            try:
                return contender.start("ECHO", "modern")
            except ValueError:
                return "rejected"

        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(lambda _: claim(), range(2)))
        self.assertEqual(results.count((1, "running")), 1)
        self.assertEqual(results.count("rejected"), 1)
        self.assertEqual(store.finish("ECHO", "modern", 1, False), (1, "ready"))
        self.assertEqual(store.start("ECHO", "modern"), (2, "running"))
        with self.assertRaises(ValueError):
            store.finish("ECHO", "modern", 1, True)
        self.assertEqual(store.get("ECHO", "modern"), (2, "running"))
        self.assertEqual(store.finish("ECHO", "modern", 2, True), (2, "done"))

    def test_committed_claim_survives_abrupt_process_exit(self):
        store = self.store_type.create(self.path)
        store.register("ECHO", "modern")
        child = (
            "import os,sys; sys.path.insert(0,sys.argv[1]); "
            "from workflow_attempt_store import AttemptStore; "
            "AttemptStore.open_existing(sys.argv[2]).start('ECHO','modern'); "
            "os._exit(17)"
        )
        result = subprocess.run(
            [sys.executable, "-B", "-c", child, str(SCRIPT.parent), str(self.path)],
            timeout=10,
            check=False,
        )
        self.assertEqual(result.returncode, 17)
        reopened = self.store_type.open_existing(self.path)
        self.assertEqual(reopened.get("ECHO", "modern"), (1, "running"))
        with self.assertRaises(ValueError):
            reopened.start("ECHO", "modern")

    def test_interruption_after_update_before_commit_rolls_back(self):
        store = self.store_type.create(self.path)
        store.register("ECHO", "modern")
        child = (
            "import os,sys; sys.path.insert(0,sys.argv[1]); "
            "from workflow_attempt_store import AttemptStore\n"
            "class InterruptedStore(AttemptStore):\n"
            " def _connect(self):\n"
            "  connection = super()._connect()\n"
            "  connection.set_trace_callback("
            "lambda statement: os._exit(19) if statement == 'COMMIT' else None)\n"
            "  return connection\n"
            "InterruptedStore(sys.argv[2]).start('ECHO','modern')\n"
        )
        result = subprocess.run(
            [sys.executable, "-B", "-c", child, str(SCRIPT.parent), str(self.path)],
            timeout=10,
            check=False,
        )
        self.assertEqual(result.returncode, 19)
        self.assertEqual(self.store_type.open_existing(self.path).get("ECHO", "modern"), (0, "ready"))

    def test_killed_waiting_claim_does_not_consume_an_attempt(self):
        store = self.store_type.create(self.path)
        store.register("ECHO", "modern")
        child = (
            "import sys; sys.path.insert(0,sys.argv[1]); "
            "from workflow_attempt_store import AttemptStore; "
            "print('READY',flush=True); "
            "AttemptStore.open_existing(sys.argv[2]).start('ECHO','modern')"
        )
        with sqlite3.connect(self.path, timeout=2) as lock:
            lock.execute("BEGIN IMMEDIATE")
            process = subprocess.Popen(
                [sys.executable, "-B", "-c", child, str(SCRIPT.parent), str(self.path)],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
            )
            ready = threading.Event()

            def wait_for_ready():
                if process.stdout.readline() == b"READY\n":
                    ready.set()

            threading.Thread(target=wait_for_ready, daemon=True).start()
            try:
                self.assertTrue(ready.wait(timeout=5), "child did not reach the claim")
                with self.assertRaises(subprocess.TimeoutExpired):
                    process.wait(timeout=0.1)
                process.kill()
                process.communicate(timeout=5)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=5)
        self.assertEqual(self.store_type.open_existing(self.path).get("ECHO", "modern"), (0, "ready"))

    def test_unknown_version_and_missing_item_fail_closed(self):
        store = self.store_type.create(self.path)
        with self.assertRaises(KeyError):
            store.start("missing", "modern")
        with sqlite3.connect(self.path, timeout=2) as connection:
            connection.execute("PRAGMA user_version = 999")
        with self.assertRaises(ValueError):
            self.store_type.open_existing(self.path)


if __name__ == "__main__":
    unittest.main()
