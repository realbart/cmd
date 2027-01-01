"""Persistent attempt accounting in a caller-supplied trusted directory."""

from contextlib import closing, contextmanager
import os
from pathlib import Path
import sqlite3

from workflow_attempt_budget import READY, finish_attempt, start_attempt

_SCHEMA_VERSION = 1
_APPLICATION_ID = 0x57415454
_LOCK_TIMEOUT_SECONDS = 1


class AttemptStore:
    """Track item/profile attempts without executing any workflow."""

    def __init__(self, path):
        self.path = Path(path).absolute()

    @classmethod
    def create(cls, path):
        """Create a new store without replacing existing state."""
        store = cls(path)
        fd = os.open(store.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        os.close(fd)
        with closing(store._connect()) as connection:
            with connection:
                connection.execute("BEGIN IMMEDIATE")
                connection.execute(
                    "CREATE TABLE attempts ("
                    "item TEXT NOT NULL, profile TEXT NOT NULL, "
                    "consumed INTEGER NOT NULL, status TEXT NOT NULL, "
                    "PRIMARY KEY (item, profile))"
                )
                connection.execute(f"PRAGMA application_id = {_APPLICATION_ID}")
                connection.execute(f"PRAGMA user_version = {_SCHEMA_VERSION}")
        return store

    @classmethod
    def open_existing(cls, path):
        """Open recognized state without creating or resetting it."""
        store = cls(path)
        if not store.path.exists():
            raise FileNotFoundError(store.path)
        with store._transaction(write=False):
            pass
        return store

    def _connect(self):
        return sqlite3.connect(
            self.path.as_uri() + "?mode=rw", uri=True, timeout=_LOCK_TIMEOUT_SECONDS
        )

    @contextmanager
    def _transaction(self, *, write):
        with closing(self._connect()) as connection:
            with connection:
                connection.execute("BEGIN IMMEDIATE" if write else "BEGIN")
                application_id = connection.execute("PRAGMA application_id").fetchone()[0]
                version = connection.execute("PRAGMA user_version").fetchone()[0]
                if application_id != _APPLICATION_ID or version != _SCHEMA_VERSION:
                    raise ValueError("unrecognized attempt store")
                yield connection

    @staticmethod
    def _key(item, profile):
        if not isinstance(item, str) or not isinstance(profile, str):
            raise TypeError("item and profile must be strings")
        if not item or not profile:
            raise ValueError("item and profile must not be empty")
        return item, profile

    @staticmethod
    def _get(connection, key):
        result = connection.execute(
            "SELECT consumed, status FROM attempts WHERE item = ? AND profile = ?", key
        ).fetchone()
        if result is None:
            raise KeyError(key)
        return result

    def register(self, item, profile):
        key = self._key(item, profile)
        with self._transaction(write=True) as connection:
            cursor = connection.execute(
                "INSERT INTO attempts (item, profile, consumed, status) "
                "VALUES (?, ?, 0, ?) ON CONFLICT (item, profile) DO NOTHING",
                (*key, READY),
            )
            if cursor.rowcount != 1:
                raise ValueError("item/profile is already registered")

    def get(self, item, profile):
        with self._transaction(write=False) as connection:
            return self._get(connection, self._key(item, profile))

    def _update(self, item, profile, transition):
        key = self._key(item, profile)
        with self._transaction(write=True) as connection:
            result = transition(*self._get(connection, key))
            connection.execute(
                "UPDATE attempts SET consumed = ?, status = ? WHERE item = ? AND profile = ?",
                (*result, *key),
            )
            return result

    def start(self, item, profile):
        return self._update(item, profile, start_attempt)

    def finish(self, item, profile, attempt, succeeded):
        if not isinstance(attempt, int) or isinstance(attempt, bool):
            raise TypeError("attempt number must be an integer")

        def finish_current(consumed, status):
            if attempt != consumed:
                raise ValueError("attempt number does not match")
            return finish_attempt(consumed, status, succeeded)

        return self._update(item, profile, finish_current)
