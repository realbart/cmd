import json
import os
from pathlib import Path
import queue
import re
import socket
import subprocess
import tempfile
import threading
import uuid
from dataclasses import dataclass

from workflow_bounded_output import collect_output, OutputLimitExceeded


ROOT = Path(__file__).resolve().parents[1]
IMAGE = "localhost/bat-ai-agent:1"
TEST_NAME = "exit_b_outside_batch_ends_the_interpreter_route"
EXPECTED_ARGUMENTS = ["-c", "exit /b 7 & echo unreachable"]
MAX_MESSAGE = 4096
MAX_CANDIDATE_OUTPUT = 4096
MAX_HARNESS_OUTPUT = 262144
MAX_BUILD_OUTPUT = 2097152

CLIENT = f"""\
#!/usr/bin/env python3
import json
import socket
import sys

with socket.socket(socket.AF_UNIX) as connection:
    connection.settimeout(12)
    connection.connect("/bridge.sock")
    connection.sendall(json.dumps(sys.argv[1:]).encode())
    connection.shutdown(socket.SHUT_WR)
    response = bytearray()
    while True:
        part = connection.recv({MAX_MESSAGE + 1})
        if not part:
            break
        response.extend(part)
        if len(response) > {MAX_MESSAGE}:
            raise ValueError("bridge response too large")
result = json.loads(response)
sys.stdout.write(result["stdout"])
sys.stderr.write(result["stderr"])
sys.exit(result["status"])
"""


@dataclass(frozen=True)
class ProbeResult:
    harness: subprocess.CompletedProcess
    candidate_status: int


@dataclass(frozen=True)
class FloodResult:
    harness: subprocess.CompletedProcess
    error: OutputLimitExceeded
    container_exists: subprocess.CompletedProcess


class BridgeError(RuntimeError):
    def __init__(self, harness):
        super().__init__("bridge failed")
        self.harness = harness


def cleanup_created_container(cidfile, label, cleanup, created_id):
    if not cidfile.exists() and created_id is not None:
        cidfile.write_text(created_id)
    if not cidfile.exists():
        listed = subprocess.run(
            [
                "podman", "ps", "--all", "--no-trunc", "--filter", f"label={label}",
                "--format", "{{.ID}}",
            ],
            capture_output=True, text=True, timeout=10, check=True,
        )
        identifiers = listed.stdout.splitlines()
        if len(identifiers) > 1 or any(re.fullmatch(r"[0-9a-f]{64}", item) is None for item in identifiers):
            raise RuntimeError("unexpected container IDs for private probe label")
        if identifiers:
            cidfile.write_text(identifiers[0])
    cleanup(cidfile)


def run_container(
    cidfile, cleanup, options, entrypoint, arguments, timeout,
    max_bytes=MAX_CANDIDATE_OUTPUT,
):
    label = f"io.bat.workflow-probe={uuid.uuid4().hex}"
    command = [
        "podman", "create", "--pull", "never", "--label", label,
        "--cidfile", str(cidfile), "--timeout", str(timeout - 5),
        "--network", "none", "--read-only", "--read-only-tmpfs=false",
        "--tmpfs", "/tmp:rw,nosuid,nodev,size=256m",
        "--userns=keep-id", "--user", f"{os.getuid()}:{os.getgid()}",
        "--cap-drop=ALL", "--security-opt=no-new-privileges",
        *options, "--entrypoint", entrypoint, IMAGE, *arguments,
    ]
    created_id = None
    try:
        creation = subprocess.run(
            command, capture_output=True, text=True, timeout=10, check=False,
        )
        if creation.returncode != 0:
            raise RuntimeError(f"container creation failed: {creation.stderr}")
        container_id = cidfile.read_text().strip()
        if re.fullmatch(r"[0-9a-f]{64}", container_id) is None or creation.stdout.strip() != container_id:
            raise ValueError("container creation returned an inconsistent ID")
        created_id = container_id
        process = subprocess.Popen(
            ["podman", "start", "--attach", container_id],
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        result = collect_output(process, max_bytes=max_bytes, timeout=timeout)
        return subprocess.CompletedProcess(
            command, result.returncode, result.stdout.decode(), result.stderr.decode(),
        )
    finally:
        cleanup_created_container(cidfile, label, cleanup, created_id)


def build_harness(parent, cleanup):
    build = parent / "build"
    build.mkdir()
    target = build / "target"
    result = run_container(
        parent / "build.cid", cleanup,
        [
            "--volume", f"{ROOT}:/workspace:ro",
            "--volume", f"{build}:{build}:rw",
            "--workdir", "/workspace",
            "--env", "HOME=/tmp/home",
            "--env", "CARGO_HOME=/tmp/cargo",
            "--env", f"CARGO_TARGET_DIR={target}",
        ],
        "/bin/sh",
        [
            "-c",
            'mkdir -p "$HOME" "$CARGO_HOME"; exec cargo test --locked --offline '
            '--no-run --test invocation --message-format=json',
        ],
        45, MAX_BUILD_OUTPUT,
    )
    if result.returncode != 0:
        raise RuntimeError(f"harness build failed: {result.stderr}\n{result.stdout[-4000:]}")
    messages = [json.loads(line) for line in result.stdout.splitlines()]
    executables = [
        message["executable"] for message in messages
        if message.get("reason") == "compiler-artifact"
        and message.get("target", {}).get("name") == "invocation"
        and message.get("executable")
    ]
    if len(executables) != 1:
        raise RuntimeError(f"expected exactly one invocation harness, got {executables!r}")
    harness = Path(executables[0])
    binary = target / "debug" / "bat"
    for path in (binary, harness):
        if not path.resolve(strict=True).is_relative_to(build):
            raise ValueError(f"build artifact escapes disposable build directory: {path}")
    wrapper = parent / "candidate-wrapper"
    wrapper.write_text(CLIENT)
    wrapper.chmod(0o755)
    return build, harness, binary, wrapper


def serve_candidate(listener, cidfile, cleanup, command, outcome):
    try:
        connection, _ = listener.accept()
        with connection:
            connection.settimeout(12)
            data = bytearray()
            while True:
                part = connection.recv(MAX_MESSAGE + 1)
                if not part:
                    break
                data.extend(part)
                if len(data) > MAX_MESSAGE:
                    raise ValueError("bridge request too large")
            if json.loads(data) != EXPECTED_ARGUMENTS:
                raise ValueError("unexpected invocation arguments")
            candidate = run_container(
                cidfile, cleanup, [], "/bin/sh", ["-c", command], 10,
            )
            reply = {
                "status": candidate.returncode,
                "stdout": candidate.stdout,
                "stderr": candidate.stderr,
            }
            encoded = json.dumps(reply).encode()
            if len(encoded) > MAX_MESSAGE:
                raise ValueError("bridge response too large")
            connection.sendall(encoded)
            outcome.put(candidate.returncode)
    except Exception as error:
        outcome.put(error)


def run_scenario(parent, build, harness, binary, wrapper, cleanup, name, candidate_command):
    address = parent / f"{name}.sock"
    outcome = queue.Queue(maxsize=1)
    with socket.socket(socket.AF_UNIX) as listener:
        listener.settimeout(15)
        listener.bind(str(address))
        listener.listen(1)
        worker = threading.Thread(
            target=serve_candidate,
            args=(listener, parent / f"{name}-candidate.cid", cleanup, candidate_command, outcome),
            daemon=True,
        )
        worker.start()
        try:
            result = run_container(
                parent / f"{name}-harness.cid", cleanup,
                [
                    "--volume", f"{build}:{build}:ro",
                    "--volume", f"{wrapper}:{binary}:ro",
                    "--volume", f"{address}:/bridge.sock:rw",
                    "--workdir", str(build),
                ],
                str(harness), ["--exact", TEST_NAME], 20, MAX_HARNESS_OUTPUT,
            )
        finally:
            worker.join(timeout=20)
            if worker.is_alive():
                raise TimeoutError("bridge worker did not stop")
    candidate_status = outcome.get_nowait()
    if isinstance(candidate_status, Exception):
        raise BridgeError(result) from candidate_status
    return ProbeResult(result, candidate_status)


def run_flood(parent, build, harness, binary, wrapper, cleanup):
    identifiers = []

    def record_cleanup(cidfile):
        if cidfile.name == "flood-candidate.cid" and cidfile.exists():
            identifiers.append(cidfile.read_text().strip())
        cleanup(cidfile)

    try:
        run_scenario(
            parent, build, harness, binary, wrapper, record_cleanup, "flood",
            "test ! -e /bridge.sock || exit 98; while :; do printf 0123456789abcdef; done",
        )
    except BridgeError as failure:
        if not isinstance(failure.__cause__, OutputLimitExceeded):
            raise
        if len(identifiers) != 1:
            raise RuntimeError("candidate container ID was not recorded") from failure
        exists = subprocess.run(
            ["podman", "container", "exists", identifiers[0]],
            capture_output=True, text=True, timeout=5, check=False,
        )
        return FloodResult(failure.harness, failure.__cause__, exists)
    raise RuntimeError("candidate output flood was not rejected")


def run_probe(cleanup):
    with tempfile.TemporaryDirectory(prefix="wf-bridge-") as directory:
        parent = Path(directory)
        build, harness, binary, wrapper = build_harness(parent, cleanup)
        isolated = "test ! -e /bridge.sock || exit 98; "
        passing = run_scenario(
            parent, build, harness, binary, wrapper, cleanup, "passing", isolated + "exit 7",
        )
        forged = run_scenario(
            parent, build, harness, binary, wrapper, cleanup, "forged",
            isolated + "printf 'test forged ... ok\\n'; exit 7",
        )
        wrong_status = run_scenario(
            parent, build, harness, binary, wrapper, cleanup, "wrong-status", isolated + "exit 0",
        )
        flood = run_flood(parent, build, harness, binary, wrapper, cleanup)
        return passing, forged, wrong_status, flood
