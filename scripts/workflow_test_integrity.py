"""Verify caller-supplied test snapshots against a trusted digest manifest."""

from collections.abc import Mapping
import hashlib
import re

_SHA256_HEX = re.compile(r"[0-9a-f]{64}")


def verify_snapshots(manifest, snapshots):
    """Reject changed, absent, unexpected or malformed test snapshots."""
    if not isinstance(manifest, Mapping) or not manifest:
        raise ValueError("test manifest must be a nonempty mapping")
    for name, digest in manifest.items():
        if not isinstance(name, str) or not name:
            raise ValueError("test identifiers must be nonempty strings")
        if not isinstance(digest, str) or _SHA256_HEX.fullmatch(digest) is None:
            raise ValueError(f"invalid SHA-256 digest for {name}")
    if not isinstance(snapshots, Mapping):
        raise ValueError("test snapshots must be a mapping")
    if manifest.keys() != snapshots.keys():
        raise ValueError("test snapshot identifiers do not match the manifest")
    for name, expected in manifest.items():
        snapshot = snapshots[name]
        if not isinstance(snapshot, bytes):
            raise ValueError(f"test snapshot must be immutable bytes: {name}")
        if hashlib.sha256(snapshot).hexdigest() != expected:
            raise ValueError(f"test snapshot does not match the manifest: {name}")
