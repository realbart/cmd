#!/usr/bin/env bash
set -Eeuo pipefail

dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/project" "$tmp/state"
cp -R "$dir" "$tmp/project/AI-setup"
export MOCK_LOG=$tmp/podman.log
export PATH="$tmp/bin:$PATH"
export XDG_STATE_HOME=$tmp/state

cat > "$tmp/bin/podman" <<'MOCK'
#!/usr/bin/env bash
set -eu
printf '%q ' "$@" >> "$MOCK_LOG"
printf '\n' >> "$MOCK_LOG"
case $1 in
    info) echo true ;;
    run)
        case " $* " in
            *" -d "*) echo mock-server ;;
            *" --cidfile "*)
                while [[ $1 != --cidfile ]]; do shift; done
                printf 'mock-agent\n' > "$2"
                ;;
        esac
        ;;
    exec)
        if [[ ${*: -2} == "ollama list" ]]; then
            exit 0
        fi
        if [[ " $* " == *" ollama run "* && ${MOCK_MODEL_FAIL:-0} == 1 ]]; then
            exit 1
        fi
        if [[ ${*: -2} == "ollama ps" ]]; then
            echo "${MOCK_PROCESSOR:-100% GPU}"
        fi
        ;;
    logs) echo 'Mock server diagnostics' ;;
    build|pull|volume|image|network|rm) ;;
    *) echo "Unexpected podman command: $*" >&2; exit 1 ;;
esac
MOCK
cat > "$tmp/bin/nvidia-smi" <<'MOCK'
#!/usr/bin/env bash
exit 0
MOCK
cat > "$tmp/bin/nvidia-ctk" <<'MOCK'
#!/usr/bin/env bash
echo 'nvidia.com/gpu=all'
MOCK
cat > "$tmp/bin/sudo" <<'MOCK'
#!/usr/bin/env bash
echo "Unexpected sudo invocation" >&2
exit 1
MOCK
cat > "$tmp/bin/awk" <<'MOCK'
#!/usr/bin/env bash
if [[ ${*: -1} == /proc/meminfo ]]; then
    echo "${MOCK_AVAILABLE_KIB:-8388608}"
else
    exec /usr/bin/awk "$@"
fi
MOCK
chmod +x "$tmp/bin/podman" "$tmp/bin/nvidia-smi" "$tmp/bin/nvidia-ctk" "$tmp/bin/sudo" "$tmp/bin/awk"

script=$tmp/project/AI-setup/setup.sh
bash -n "$script"
if bash "$script" start invalid > "$tmp/invalid.log" 2>&1; then
    echo "An invalid mode was accepted" >&2
    exit 1
fi
[[ ! -e $MOCK_LOG ]] || { echo "Invalid mode invoked Podman" >&2; exit 1; }

bash "$script" start gpu > "$tmp/start.log" 2>&1
[[ $(grep -c '^rm -f mock-server ' "$MOCK_LOG") == 2 ]]
[[ $(grep -c '^rm -f mock-agent ' "$MOCK_LOG") == 1 ]]
grep -q -- '--network pasta' "$MOCK_LOG"
grep -q -- '--network none' "$MOCK_LOG"
grep -q -- '--network container:mock-server' "$MOCK_LOG"
grep -q -- '--device nvidia.com/gpu=all' "$MOCK_LOG"
grep -q -- 'OLLAMA_CONTEXT_LENGTH=16384' "$MOCK_LOG"
python3 - "$tmp/project/AI-setup/opencode.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    config = json.load(file)
limit = config["provider"]["ollama"]["models"]["qwen3:4b"]["limit"]
assert limit["context"] == 16384 and 0 < limit["output"] < limit["context"]
assert config["provider"]["ollama"]["models"]["qwen3:4b"]["options"]["reasoningEffort"] == "none"
PY
backups=("$XDG_STATE_HOME"/bat-ai/backups/*.tar.gz)
[[ ${#backups[@]} == 1 && -f ${backups[0]} ]]
tar -tzf "${backups[0]}" | grep -q '^project/AI-setup/setup.sh$'

: > "$MOCK_LOG"
if MOCK_PROCESSOR='100% CPU' bash "$script" run gpu > "$tmp/cpu.log" 2>&1; then
    echo "A CPU-only GPU run was accepted" >&2
    exit 1
fi
grep -q 'Model draait niet aantoonbaar op de GPU' "$tmp/cpu.log"
! grep -q -- '--cidfile' "$MOCK_LOG"
grep -q '^rm -f mock-server ' "$MOCK_LOG"

: > "$MOCK_LOG"
if MOCK_MODEL_FAIL=1 bash "$script" run cpu > "$tmp/model-error.log" 2>&1; then
    echo "A failed model test was accepted" >&2
    exit 1
fi
grep -q 'Mock server diagnostics' "$tmp/model-error.log"
grep -q 'Modeltest mislukt' "$tmp/model-error.log"
! grep -q -- '--cidfile' "$MOCK_LOG"
grep -q '^rm -f mock-server ' "$MOCK_LOG"

: > "$MOCK_LOG"
if MOCK_AVAILABLE_KIB=1000000 bash "$script" run cpu > "$tmp/memory.log" 2>&1; then
    echo "A run with insufficient available memory was accepted" >&2
    exit 1
fi
grep -q 'Minder dan 6 GiB RAM beschikbaar' "$tmp/memory.log"
! grep -q '^run ' "$MOCK_LOG"

echo "Setup tests passed (mocked Podman; no real GPU or containers tested)."
