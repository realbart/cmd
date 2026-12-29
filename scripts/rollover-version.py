#!/usr/bin/env python3
"""Advance the patch version after the hourly build number is exhausted."""

import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import tomllib

HOUR = 3600
DAY = 24 * HOUR
MAX_BUILD = 65535


def replace_field(text, section, field, value):
    pattern = rf"(?ms)(^\[{re.escape(section)}\]\s*\n)(.*?)(?=^\[|\Z)"
    match = re.search(pattern, text)
    if not match:
        raise ValueError(f"missing [{section}] in Cargo.toml")
    body, count = re.subn(
        rf'(?m)^({re.escape(field)}[ \t]*=[ \t]*)("[^"\n]*"|[0-9]+)([ \t]*)(?=#|$)',
        lambda item: item.group(1) + value + item.group(3),
        match.group(2),
    )
    if count != 1:
        raise ValueError(f"expected exactly one {field} in [{section}]")
    return text[:match.start(2)] + body + text[match.end(2):]


def write_atomic(path, data):
    mode = path.stat().st_mode & 0o777
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as temporary:
        name = Path(temporary.name)
        try:
            temporary.write(data)
            temporary.flush()
            os.fchmod(temporary.fileno(), mode)
            os.replace(name, path)
        finally:
            name.unlink(missing_ok=True)


def rollover(root, now):
    manifest = root / "Cargo.toml"
    original = manifest.read_bytes()
    text = original.decode("utf-8")
    data = tomllib.loads(text)
    epoch = data["package"]["metadata"]["bat"]["build-epoch"]
    if not isinstance(epoch, int) or epoch < 0 or epoch % DAY:
        raise ValueError("build-epoch must be a nonnegative UTC midnight")
    if now < epoch or (now - epoch) // HOUR <= MAX_BUILD:
        raise ValueError("the build number has not exceeded 65535")
    parts = data["package"]["version"].split(".")
    if len(parts) != 3 or not all(part.isascii() and part.isdigit() for part in parts):
        raise ValueError("package version must have three numeric components")
    parts[2] = str(int(parts[2]) + 1)
    text = replace_field(text, "package", "version", '"' + ".".join(parts) + '"')
    text = replace_field(text, "package.metadata.bat", "build-epoch", str(now // DAY * DAY))
    write_atomic(manifest, text.encode("utf-8"))
    try:
        subprocess.run(
            ["cargo", "update", "--offline", "--package", "bat", "--manifest-path", str(manifest)],
            check=True,
            timeout=120,
        )
    except (OSError, subprocess.SubprocessError):
        write_atomic(manifest, original)
        raise
    return ".".join(parts)


def main():
    root = Path(__file__).resolve().parent.parent
    try:
        version = rollover(root, int(time.time()))
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print(f"version rollover failed: {error}", file=sys.stderr)
        return 1
    print(f"Version advanced to {version}; run cargo build again.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
