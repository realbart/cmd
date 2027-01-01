#!/usr/bin/env bash
set -euo pipefail

if (( $# != 0 )); then
    echo "Usage: bash scripts/test-workflow.sh" >&2
    exit 2
fi

cd -- "$(dirname -- "$0")/.."

exec timeout --kill-after=5s 45s podman run \
    --rm --pull never --timeout 35 --network none \
    --userns=keep-id --user "$(id -u):$(id -g)" \
    --cap-drop=ALL --security-opt=no-new-privileges \
    --tmpfs /tmp:rw,nosuid,nodev,size=128m \
    -e HOME=/tmp \
    -v "$PWD:/workspace:ro" --workdir /workspace \
    --entrypoint python3 localhost/bat-ai-agent:1 \
    -B -m unittest discover -s tests -p 'test_workflow_*.py' -v
