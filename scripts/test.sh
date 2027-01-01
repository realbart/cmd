#!/usr/bin/env bash
# Runs every recorded check: the container tests, then the real-pwsh test on the host.
# Prints a summary; the complete output is shown only for a step that fails.
set -uo pipefail

cd -- "$(dirname -- "$0")/.."
log=$(mktemp)
trap 'rm -f "$log"' EXIT
failed=0

step() {
    local name=$1
    shift
    if "$@" >"$log" 2>&1; then
        echo "PASS $name"
        grep -E '^test result|PASS|SKIP' "$log" | sed 's/^/     /'
    else
        echo "FAIL $name"
        cat "$log"
        failed=1
    fi
}

step "container tests" bash scripts/test-focused.sh
step "version rollover" timeout --kill-after=5s 150s python3 -B -m unittest discover -s tests -p test_version_rollover.py
step "Wine comparison" timeout --kill-after=5s 90s python3 -B -m unittest discover -s tests -p test_wine_comparison.py
step "workflow attempt budget" bash scripts/test-workflow.sh
step "workflow read-only mount" bash scripts/test-workflow-boundary.sh
step "host build" timeout 120 cargo build --offline --locked
step "pwsh terminal" timeout 200 python3 scripts/test-pwsh-terminal.py
step "reference runner" timeout --kill-after=5s 330s python3 scripts/test-reference-runner.py
exit "$failed"
