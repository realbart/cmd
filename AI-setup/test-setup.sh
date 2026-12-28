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
        if [[ ${*: -2} == "ollama ps" ]]; then
            echo "${MOCK_PROCESSOR:-100% GPU}"
        fi
        ;;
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
chmod +x "$tmp/bin/podman" "$tmp/bin/nvidia-smi" "$tmp/bin/nvidia-ctk" "$tmp/bin/sudo"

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
grep -q '^network create --internal ' "$MOCK_LOG"
grep -q -- '--device nvidia.com/gpu=all' "$MOCK_LOG"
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

echo "Setup tests passed (mocked Podman; no real GPU or containers tested)."
