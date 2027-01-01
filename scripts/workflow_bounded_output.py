"""Bound direct-child output; container and process-tree cleanup remain the caller's job."""

import math
import os
import selectors
import subprocess
import time


READ_SIZE = 65536
REAP_TIMEOUT = 5


class OutputLimitExceeded(Exception):
    def __init__(self, limit, stdout, stderr):
        super().__init__(f"combined output exceeded {limit} bytes")
        self.limit = limit
        self.stdout = bytes(stdout)
        self.stderr = bytes(stderr)


def _validate(process, max_bytes, timeout):
    if os.name != "posix":
        raise NotImplementedError("bounded pipe collection requires POSIX")
    if isinstance(max_bytes, bool) or not isinstance(max_bytes, int):
        raise TypeError("max_bytes must be an integer")
    if max_bytes < 0:
        raise ValueError("max_bytes must not be negative")
    if isinstance(timeout, bool) or not isinstance(timeout, (int, float)):
        raise TypeError("timeout must be a number")
    try:
        valid_timeout = math.isfinite(timeout) and timeout > 0
    except OverflowError as error:
        raise ValueError("timeout must be finite") from error
    if not valid_timeout:
        raise ValueError("timeout must be finite and positive")
    if process.stdout is None or process.stderr is None or process.stdout is process.stderr:
        raise ValueError("separate stdout and stderr pipes are required")


def _remaining(deadline, process, timeout, stdout, stderr):
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        raise subprocess.TimeoutExpired(
            process.args, timeout, output=bytes(stdout), stderr=bytes(stderr),
        )
    return remaining


def _read_streams(process, max_bytes, timeout, deadline, stdout, stderr):
    with selectors.DefaultSelector() as selector:
        for stream, output in ((process.stdout, stdout), (process.stderr, stderr)):
            os.set_blocking(stream.fileno(), False)
            selector.register(stream, selectors.EVENT_READ, output)
        while selector.get_map():
            remaining = _remaining(deadline, process, timeout, stdout, stderr)
            for key, _ in selector.select(remaining):
                available = max_bytes - len(stdout) - len(stderr)
                try:
                    chunk = os.read(key.fd, min(READ_SIZE, available + 1))
                except BlockingIOError:
                    continue
                if not chunk:
                    selector.unregister(key.fileobj)
                    continue
                key.data.extend(chunk[:available])
                if len(chunk) > available:
                    raise OutputLimitExceeded(max_bytes, stdout, stderr)


def collect_output(process, *, max_bytes, timeout):
    """Consume and close exclusive pipes; invalid arguments leave the child untouched."""
    _validate(process, max_bytes, timeout)
    stdout, stderr = bytearray(), bytearray()
    deadline = time.monotonic() + timeout
    try:
        _read_streams(process, max_bytes, timeout, deadline, stdout, stderr)
        remaining = _remaining(deadline, process, timeout, stdout, stderr)
        try:
            status = process.wait(timeout=remaining)
        except subprocess.TimeoutExpired as error:
            raise subprocess.TimeoutExpired(
                process.args, timeout, output=bytes(stdout), stderr=bytes(stderr),
            ) from error
        return subprocess.CompletedProcess(process.args, status, bytes(stdout), bytes(stderr))
    except BaseException:
        if process.poll() is None:
            process.kill()
        process.wait(timeout=REAP_TIMEOUT)
        raise
    finally:
        process.stdout.close()
        process.stderr.close()
