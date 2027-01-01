#!/usr/bin/env bash
set -euo pipefail

if (( $# != 0 )); then
    echo "Usage: bash scripts/test-workflow-boundary.sh" >&2
    exit 2
fi

cd -- "$(dirname -- "$0")/.."
exec timeout --kill-after=5s 480s python3 -B tests/workflow_boundary_probe.py
