#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."

exec timeout --kill-after=5s 120s podman run \
    --rm --pull never --timeout 115 --network none \
    --userns=keep-id --user "$(id -u):$(id -g)" \
    --cap-drop=ALL --security-opt=no-new-privileges \
    --tmpfs /tmp:rw,nosuid,nodev,size=2g \
    -e HOME=/tmp/home -e CARGO_HOME=/tmp/cargo -e CARGO_TARGET_DIR=/tmp/target \
    -v "$PWD:/workspace:ro" --workdir /workspace \
    --entrypoint sh localhost/bat-ai-agent:1 \
    -c 'mkdir -p "$HOME" "$CARGO_HOME"; exec cargo test --locked --offline --no-fail-fast --bin batd --test idle_shutdown --test command_output --test protocol --test concurrent --test auth --test cleanup --test diagnostics --test endpoint --test readiness "$@"' sh "$@"
