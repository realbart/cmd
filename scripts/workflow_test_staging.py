"""Stage verified test bytes in a caller-supplied trusted private directory."""

from collections.abc import Mapping
from contextlib import contextmanager
from pathlib import Path
import tempfile

from workflow_test_integrity import verify_snapshots


def _validate_identifiers(names):
    for name in names:
        parts = name.split("/")
        if any(part in ("", ".", "..") for part in parts):
            raise ValueError(f"invalid test identifier: {name!r}")
        if any(character in name for character in ("\\", ":", "\0")):
            raise ValueError(f"invalid test identifier: {name!r}")
        if any("/".join(parts[:index]) in names for index in range(1, len(parts))):
            raise ValueError(f"conflicting test identifier: {name!r}")


@contextmanager
def stage_tests(parent, manifest, snapshots):
    """Materialize verified snapshots until the caller leaves the context."""
    if not isinstance(manifest, Mapping) or not isinstance(snapshots, Mapping):
        raise ValueError("manifest and snapshots must be mappings")
    manifest = dict(manifest)
    snapshots = dict(snapshots)
    verify_snapshots(manifest, snapshots)
    _validate_identifiers(snapshots)
    with tempfile.TemporaryDirectory(prefix="workflow-tests-", dir=parent) as directory:
        root = Path(directory)
        for name, contents in snapshots.items():
            path = root.joinpath(*name.split("/"))
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("xb") as file:
                file.write(contents)
        yield root
