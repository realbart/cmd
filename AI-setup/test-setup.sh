#!/usr/bin/env bash
set -Eeuo pipefail

dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/project" "$tmp/state" "$tmp/worktmp"
cp -R "$dir" "$tmp/project/AI-setup"
printf 'Initial test progress\n' > "$tmp/project/PROGRESS.md"
export MOCK_LOG=$tmp/podman.log
export MOCK_SEQUENCE_STATE=$tmp/sequence-count
export MOCK_CONFIG_PROMPT=$tmp/project/AI-setup/prompt.txt
export MOCK_CAPTURED_PROMPT=$tmp/agent-prompt
export MOCK_AGENT_HOME=$tmp/agent-home
export PATH="$tmp/bin:$PATH"
export XDG_STATE_HOME=$tmp/state
export TMPDIR=$tmp/worktmp

cat > "$tmp/bin/podman" <<'MOCK'
#!/usr/bin/env bash
set -eu
printf '%q ' "$@" >> "$MOCK_LOG"
printf '\n' >> "$MOCK_LOG"
case $1 in
    info) echo true ;;
    run)
        case " $* " in
            *" opencode debug rg files "*)
                [[ ${MOCK_SEARCH_FAIL:-0} != 1 ]] || exit 1
                ;;
            *" -d "*) echo mock-server ;;
            *" --cidfile "*)
                args=("$@")
                for ((i = 0; i + 1 < ${#args[@]}; i++)); do
                    [[ ${args[i]} == sh && ${args[i+1]} == -c ]] && break
                done
                ((i + 1 < ${#args[@]})) || { echo "Missing agent command" >&2; exit 1; }
                HOME="$MOCK_AGENT_HOME" "${args[@]:i}"
                handoff=
                project=
                for arg in "$@"; do
                    case $arg in
                        *:/run/bat-step:rw) handoff=${arg%:/run/bat-step:rw} ;;
                        *:/workspace:rw) project=${arg%:/workspace:rw} ;;
                    esac
                done
                [[ -n $handoff ]] || { echo "Missing handoff mount" >&2; exit 1; }
                [[ -n $project ]] || { echo "Missing project mount" >&2; exit 1; }
                while [[ $1 != --cidfile ]]; do shift; done
                printf 'mock-agent' > "$2"
                sleep "${MOCK_AGENT_DELAY:-0}"
                result=STOP
                if [[ -n ${MOCK_AGENT_SEQUENCE:-} ]]; then
                    count=0
                    [[ ! -f $MOCK_SEQUENCE_STATE ]] || read -r count < "$MOCK_SEQUENCE_STATE"
                    IFS=, read -ra results <<< "$MOCK_AGENT_SEQUENCE"
                    [[ $count -lt ${#results[@]} ]] || { echo "Unexpected agent run" >&2; exit 1; }
                    result=${results[$count]}
                    printf '%s\n' "$((count + 1))" > "$MOCK_SEQUENCE_STATE"
                fi
                if [[ $result == CONTINUE && ${MOCK_NO_PROGRESS:-0} != 1 ]]; then
                    printf 'Mock step %s\n' "${count:-0}" >> "$project/PROGRESS.md"
                fi
                [[ $result == MISSING ]] || printf '%s\n' "$result" > "$handoff/status"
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
cat > "$tmp/bin/cat" <<'MOCK'
#!/usr/bin/env bash
if [[ ${1:-} == /config/prompt.txt ]]; then
    exec /bin/cat "$MOCK_CONFIG_PROMPT"
fi
exec /bin/cat "$@"
MOCK
cat > "$tmp/bin/opencode" <<'MOCK'
#!/usr/bin/env bash
[[ $1 == run ]] || exit 1
printf '%s' "${@: -1}" > "$MOCK_CAPTURED_PROMPT"
MOCK
chmod +x "$tmp/bin/podman" "$tmp/bin/nvidia-smi" "$tmp/bin/nvidia-ctk" "$tmp/bin/sudo" "$tmp/bin/awk" "$tmp/bin/cat" "$tmp/bin/opencode"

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
grep -q -- '--title' "$MOCK_LOG"
grep -q -- 'opencode\\ debug\\ rg\\ files' "$MOCK_LOG"
for instruction in /run/bat-step/status CONTINUE STOP BLOCKED; do
    grep -Fq -- "$instruction" "$MOCK_CAPTURED_PROMPT" || {
        echo "Agent prompt does not explain handoff: $instruction" >&2
        exit 1
    }
done
grep -Fq 'Work on the bat project described in specifications/' "$MOCK_CAPTURED_PROMPT"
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
if MOCK_SEARCH_FAIL=1 bash "$script" run cpu > "$tmp/search-error.log" 2>&1; then
    echo "An unavailable offline search tool was accepted" >&2
    exit 1
fi
grep -q 'Offline zoekfunctie ontbreekt of werkt niet' "$tmp/search-error.log"
! grep -q -- '--cidfile' "$MOCK_LOG"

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

: > "$MOCK_LOG"
MOCK_AGENT_SEQUENCE=CONTINUE,CONTINUE,STOP bash "$script" run cpu > "$tmp/multiple.log" 2>&1
[[ $(grep -c -- '--cidfile' "$MOCK_LOG") == 3 ]]
[[ $(grep -c '^rm -f mock-agent ' "$MOCK_LOG") == 3 ]]
[[ $(grep -c -- 'size=2g' "$MOCK_LOG") == 3 ]]
grep -q 'Agentsessie 2 heeft voortgang gemeld' "$tmp/multiple.log"
grep -q 'Agentsessie 3 meldt dat geen volgende stap klaarstaat' "$tmp/multiple.log"
rm -f -- "$MOCK_SEQUENCE_STATE"

: > "$MOCK_LOG"
if MOCK_AGENT_SEQUENCE=CONTINUE,STOP MOCK_NO_PROGRESS=1 \
    bash "$script" run cpu > "$tmp/no-progress.log" 2>&1; then
    echo "An unchanged progress record was accepted" >&2
    exit 1
fi
[[ $(grep -c -- '--cidfile' "$MOCK_LOG") == 1 ]]
grep -q 'PROGRESS.md is niet bijgewerkt' "$tmp/no-progress.log"
rm -f -- "$MOCK_SEQUENCE_STATE"

for result in MISSING INVALID BLOCKED; do
    : > "$MOCK_LOG"
    if MOCK_AGENT_SEQUENCE=$result bash "$script" run cpu > "$tmp/handoff-$result.log" 2>&1; then
        echo "Invalid or blocked handoff $result was accepted" >&2
        exit 1
    fi
    [[ $(grep -c -- '--cidfile' "$MOCK_LOG") == 1 ]]
    grep -q '^rm -f mock-agent ' "$MOCK_LOG"
    grep -q '^rm -f mock-server ' "$MOCK_LOG"
    rm -f -- "$MOCK_SEQUENCE_STATE"
done
grep -q 'geen geldige overdrachtsstatus' "$tmp/handoff-MISSING.log"
grep -q 'ongeldige overdrachtsstatus' "$tmp/handoff-INVALID.log"
grep -q 'meldt een blokkade' "$tmp/handoff-BLOCKED.log"

timeout --kill-after=5s 45s env MOCK_AGENT_DELAY=32 \
    bash "$script" run cpu > "$tmp/progress.log" 2>&1
grep -q 'Bezig: Lokaal model testen' "$tmp/progress.log"
grep -q 'Bezig: Agentsessie 1: één stap; de exacte interne actie is niet zichtbaar' "$tmp/progress.log"
grep -q '^Nog bezig: Agentsessie 1: één stap; de exacte interne actie is niet zichtbaar' "$tmp/progress.log"

: > "$MOCK_LOG"
if timeout --kill-after=5s 3s env MOCK_AGENT_DELAY=20 \
    bash "$script" run cpu > "$tmp/interrupted.log" 2>&1; then
    echo "The interrupted run unexpectedly succeeded" >&2
    exit 1
else
    status=$?
    [[ $status == 124 ]] || { echo "Unexpected interruption status: $status" >&2; exit 1; }
fi
grep -q 'Tijdelijke containers en bestanden opruimen' "$tmp/interrupted.log"
grep -q -- '--cidfile' "$MOCK_LOG"
grep -q '^rm -f mock-agent ' "$MOCK_LOG"
grep -q '^rm -f mock-server ' "$MOCK_LOG"
rm -f -- "$MOCK_SEQUENCE_STATE"

: > "$MOCK_LOG"
python3 - "$script" "$tmp/sigint.log" <<'PY'
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

script, output = sys.argv[1:]
env = dict(os.environ, MOCK_AGENT_DELAY="20")
with open(output, "w", encoding="utf-8") as log:
    process = subprocess.Popen(
        ["bash", script, "run", "cpu"],
        stdout=log,
        stderr=subprocess.STDOUT,
        env=env,
        start_new_session=True,
    )
    try:
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            if "--cidfile" in Path(env["MOCK_LOG"]).read_text():
                break
            if process.poll() is not None:
                raise AssertionError(f"Setup exited early: {process.returncode}")
            time.sleep(0.05)
        else:
            raise AssertionError("Agent did not start")
        os.kill(process.pid, signal.SIGINT)
        assert process.wait(timeout=15) == 130
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
log = Path(env["MOCK_LOG"]).read_text()
assert "rm -f mock-agent " in log
assert "rm -f mock-server " in log
assert "Tijdelijke containers en bestanden opruimen" in Path(output).read_text()
PY

if compgen -G "$TMPDIR/bat-ai-progress.*" >/dev/null; then
    echo "A progress directory was left behind" >&2
    exit 1
fi

echo "Setup tests passed (mocked Podman; no real GPU or containers tested)."
