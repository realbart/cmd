#!/usr/bin/env bash
set -Eeuo pipefail

dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
project=$(cd -- "$dir/.." && pwd -P)
image=localhost/bat-ai-agent:1
ollama_image=docker.io/ollama/ollama@sha256:668c3d617fb5909328accbb74eb435e2fde5573a6b8227636c6d90fa0abf52b5
model=qwen3:4b
volume=bat-ai-ollama-models
server_id=
agent_cidfile=
agent_runner_pid=
session_dir=
key_dir=
progress_dir=
progress_pid=

fail() { printf 'Fout: %s\n' "$*" >&2; exit 1; }

progress() {
    printf '%s\n' "$1" > "$progress_dir/phase.next"
    mv -f -- "$progress_dir/phase.next" "$progress_dir/phase"
    printf 'Bezig: %s\n' "$1" >&2
}

start_progress() {
    progress_dir=$(mktemp -d "${TMPDIR:-/tmp}/bat-ai-progress.XXXXXXXX")
    mkfifo -- "$progress_dir/stop"
    exec {progress_fd}<>"$progress_dir/stop"
    progress "Setup starten"
    local progress_parent=$BASHPID
    (
        exec {progress_fd}>&-
        exec {progress_read_fd}<"$progress_dir/stop"
        while :; do
            kill -0 "$progress_parent" 2>/dev/null || break
            if IFS= read -r -t 30 -u "$progress_read_fd" _; then
                break
            else
                status=$?
                ((status == 1)) && break
                if ((status <= 128)); then
                    echo "Fout: voortgangskanaal onverwacht gesloten." >&2
                    exit 1
                fi
            fi
            IFS= read -r phase < "$progress_dir/phase"
            printf 'Nog bezig: %s\n' "$phase" >&2
        done
    ) &
    progress_pid=$!
}

cleanup() {
    trap '' INT TERM
    local id
    if [[ -n $progress_pid ]]; then
        progress "Tijdelijke containers en bestanden opruimen" ||
            echo "Waarschuwing: opruimstatus niet bijgewerkt." >&2
    fi
    if [[ -n $agent_runner_pid ]]; then
        kill -TERM "$agent_runner_pid" 2>/dev/null || true
        wait "$agent_runner_pid" 2>/dev/null || true
    fi
    if [[ -n $agent_cidfile && -s $agent_cidfile ]]; then
        id=$(< "$agent_cidfile")
        timeout --kill-after=5s 30s podman rm -f "$id" >/dev/null ||
            echo "Waarschuwing: agentcontainer niet opgeruimd: $id" >&2
    fi
    if [[ -n $server_id ]]; then
        timeout --kill-after=5s 30s podman rm -f "$server_id" >/dev/null ||
            echo "Waarschuwing: Ollama-container niet opgeruimd: $server_id" >&2
    fi
    if [[ -n $session_dir ]]; then
        rm -f -- "$session_dir/handoff/status"
        rmdir -- "$session_dir/handoff" ||
            echo "Waarschuwing: overdrachtsmap niet opgeruimd: $session_dir/handoff" >&2
        rm -f -- "$session_dir/agent.cid"
        rmdir -- "$session_dir" || echo "Waarschuwing: tijdelijke map niet opgeruimd: $session_dir" >&2
    fi
    if [[ -n $key_dir ]]; then
        rm -f -- "$key_dir/key.asc" "$key_dir/key.gpg" "$key_dir/source.list" \
            "$key_dir/pubring.kbx" "$key_dir/trustdb.gpg" "$key_dir/pubring.kbx~"
        rmdir -- "$key_dir" || echo "Waarschuwing: tijdelijke sleutelmap niet opgeruimd: $key_dir" >&2
    fi
    if [[ -n $progress_pid ]]; then
        printf 'stop\n' >&"$progress_fd" ||
            echo "Waarschuwing: voortgangsmelder niet bereikbaar." >&2
        wait "$progress_pid" ||
            echo "Waarschuwing: voortgangsmelder is onverwacht gestopt." >&2
        exec {progress_fd}>&-
    fi
    if [[ -n $progress_dir ]]; then
        rm -f -- "$progress_dir/phase" "$progress_dir/phase.next" "$progress_dir/stop"
        rmdir -- "$progress_dir" || echo "Waarschuwing: voortgangsmap niet opgeruimd: $progress_dir" >&2
    fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

install_host() {
    progress "Hostvereisten controleren"
    local mode=$1
    [[ $mode == gpu || $mode == cpu ]] || fail "Kies expliciet: gpu of cpu."
    [[ $(id -u) != 0 ]] || fail "Start dit script als gewone gebruiker, niet met sudo."
    [[ -r /etc/os-release ]] || fail "Kan de Linux-distributie niet bepalen."
    local distro
    distro=$(. /etc/os-release; printf '%s' "$ID")
    [[ $distro == ubuntu ]] || fail "Automatische hostinstallatie ondersteunt momenteel alleen Ubuntu."
    command -v sudo >/dev/null || fail "sudo ontbreekt."
    command -v timeout >/dev/null || fail "GNU timeout ontbreekt."

    local -a packages=() prerequisites=()
    command -v podman >/dev/null || packages+=(podman)
    if [[ $mode == gpu ]]; then
        command -v nvidia-smi >/dev/null || fail "NVIDIA-driver ontbreekt; installeer eerst de driver."
        timeout --kill-after=5s 30s nvidia-smi >/dev/null ||
            fail "NVIDIA-driver is niet bruikbaar."
        command -v nvidia-ctk >/dev/null || packages+=(nvidia-container-toolkit-base)
    fi
    if ((${#packages[@]})); then
        echo "Systeeminstallatie nodig: ${packages[*]}. Dit wijzigt pakketten voor alle gebruikers."
        echo "sudo kan eenmalig om autorisatie vragen."
        progress "Pakketlijsten vernieuwen; sudo-autorisatie kan nodig zijn"
        timeout --kill-after=10s 10m sudo -A apt-get update
        if [[ $mode == gpu ]] && ! command -v nvidia-ctk >/dev/null; then
            local candidate
            candidate=$(apt-cache policy nvidia-container-toolkit-base | awk '/Candidate:/ {print $2}')
            if [[ -z $candidate || $candidate == "(none)" ]]; then
                command -v curl >/dev/null || prerequisites+=(curl)
                command -v gpg >/dev/null || prerequisites+=(gnupg)
                [[ -r /etc/ssl/certs/ca-certificates.crt ]] || prerequisites+=(ca-certificates)
                if ((${#prerequisites[@]})); then
                    progress "Vereiste installatiehulpmiddelen installeren"
                    timeout --kill-after=30s 30m sudo -A env DEBIAN_FRONTEND=noninteractive \
                        apt-get install --no-remove -y "${prerequisites[@]}"
                fi
                progress "NVIDIA-pakketbron configureren"
                configure_nvidia_repository
                progress "Pakketlijsten met NVIDIA-bron vernieuwen"
                timeout --kill-after=10s 10m sudo -A apt-get update
            fi
        fi
        progress "Hostpakketten installeren"
        timeout --kill-after=30s 30m sudo -A env DEBIAN_FRONTEND=noninteractive \
            apt-get install --no-remove -y "${packages[@]}"
    fi
    progress "Rootless Podman en NVIDIA-configuratie controleren"
    require_engine
    if [[ $mode == gpu ]]; then
        command -v nvidia-ctk >/dev/null || fail "NVIDIA Container Toolkit is niet beschikbaar na installatie."
        local devices
        devices=$(timeout --kill-after=5s 30s nvidia-ctk cdi list 2>&1) ||
            fail "NVIDIA CDI kon niet worden gecontroleerd: $devices"
        printf '%s\n' "$devices"
        if [[ $devices != *nvidia.com/gpu=all* ]]; then
            [[ ! -e /var/run/cdi/nvidia.yaml && ! -e /etc/cdi/nvidia.yaml ]] ||
                fail "Een bestaande NVIDIA CDI-configuratie bevat geen nvidia.com/gpu=all; controleer deze handmatig."
            echo "NVIDIA CDI-configuratie genereren in /var/run/cdi/nvidia.yaml."
            progress "NVIDIA CDI-configuratie genereren"
            timeout --kill-after=5s 30s sudo -A install -d -m 755 /var/run/cdi
            timeout --kill-after=5s 30s sudo -A nvidia-ctk cdi generate --output=/var/run/cdi/nvidia.yaml
            devices=$(timeout --kill-after=5s 30s nvidia-ctk cdi list 2>&1) ||
                fail "NVIDIA CDI kon na configuratie niet worden gecontroleerd: $devices"
            printf '%s\n' "$devices"
            [[ $devices == *nvidia.com/gpu=all* ]] || fail "NVIDIA CDI-device ontbreekt na configuratie."
        fi
    fi
}

configure_nvidia_repository() {
    local keyring=/usr/share/keyrings/bat-ai-nvidia-container.gpg
    local source=/etc/apt/sources.list.d/bat-ai-nvidia-container.list
    local fingerprint=C95B321B61E88C1809C4F759DDCAE044F796ECB0
    command -v curl >/dev/null || fail "curl ontbreekt; installeer curl en probeer opnieuw."
    command -v gpg >/dev/null || fail "gpg ontbreekt; installeer gnupg en probeer opnieuw."
    if { [[ -f /etc/apt/sources.list ]] &&
            grep -q -F 'nvidia.github.io/libnvidia-container/stable/deb' /etc/apt/sources.list; } ||
        grep -R -l -F 'nvidia.github.io/libnvidia-container/stable/deb' \
            /etc/apt/sources.list.d 2>/dev/null | grep -v -F "$source" >/dev/null; then
        fail "Er bestaat al een NVIDIA-pakketbron, maar het toolkitpakket is niet beschikbaar. Controleer die bron."
    fi

    key_dir=$(mktemp -d "${TMPDIR:-/tmp}/bat-ai-key.XXXXXXXX")
    timeout --kill-after=5s 60s curl --fail --silent --show-error --location \
        --max-time 50 https://nvidia.github.io/libnvidia-container/gpgkey -o "$key_dir/key.asc"
    local actual keys
    keys=$(gpg --homedir "$key_dir" --batch --show-keys --with-colons "$key_dir/key.asc")
    [[ $(awk -F: '$1 == "pub" {count++} END {print count+0}' <<< "$keys") == 1 ]] ||
        fail "NVIDIA-sleutelbestand bevat niet precies één primaire sleutel."
    actual=$(awk -F: '$1 == "fpr" {print $10; exit}' <<< "$keys")
    [[ $actual == "$fingerprint" ]] || fail "Onverwachte NVIDIA-sleutelvingerafdruk: $actual"
    gpg --homedir "$key_dir" --batch --yes --dearmor --output "$key_dir/key.gpg" "$key_dir/key.asc"
    printf 'deb [signed-by=%s] https://nvidia.github.io/libnvidia-container/stable/deb/$(ARCH) /\n' \
        "$keyring" > "$key_dir/source.list"

    if [[ -e $keyring ]] && ! cmp -s "$key_dir/key.gpg" "$keyring"; then
        fail "Bestaande sleutel $keyring wijkt af; deze wordt niet overschreven."
    fi
    if [[ -e $source ]] && ! cmp -s "$key_dir/source.list" "$source"; then
        fail "Bestaande pakketbron $source wijkt af; deze wordt niet overschreven."
    fi
    echo "NVIDIA-pakketbron toevoegen: $source"
    [[ -e $keyring ]] || timeout --kill-after=5s 30s sudo -A install -m 644 "$key_dir/key.gpg" "$keyring"
    [[ -e $source ]] || timeout --kill-after=5s 30s sudo -A install -m 644 "$key_dir/source.list" "$source"
}

backup_project() {
    progress "Lokale veiligheidskopie van de projectmap maken"
    local state_root=${XDG_STATE_HOME:-$HOME/.local/state}
    local backup_dir archive
    backup_dir=$(realpath -m -- "$state_root/bat-ai/backups")
    [[ $backup_dir != "$project" && $backup_dir != "$project/"* ]] ||
        fail "De back-uplocatie moet buiten de projectmap liggen: $backup_dir"
    umask 077
    mkdir -p -- "$backup_dir"
    archive=$(mktemp "$backup_dir/bat-$(date +%Y%m%d-%H%M%S)-XXXXXXXX.tar.gz")
    echo "Lokale veiligheidskopie maken: $archive"
    if ! timeout --kill-after=30s 1h tar -C "$(dirname -- "$project")" -czf "$archive" -- "$(basename -- "$project")"; then
        rm -f -- "$archive"
        fail "Back-up mislukt; de agent wordt niet gestart."
    fi
    echo "Voor bescherming tegen schijfschade blijft een aparte back-up nodig."
}

require_engine() {
    command -v podman >/dev/null || fail "Podman ontbreekt. Zie AI-setup/README.md."
    command -v timeout >/dev/null || fail "GNU timeout ontbreekt."
    [[ $(timeout --kill-after=5s 30s podman info --format '{{.Host.Security.Rootless}}') == true ]] ||
        fail "Gebruik rootless Podman als gewone gebruiker, niet als root."
}

wait_server() {
    local deadline=$((SECONDS + 60))
    while ((SECONDS < deadline)); do
        if timeout --kill-after=2s 5s podman exec "$server_id" ollama list >/dev/null 2>&1; then
            return
        fi
        sleep 1
    done
    timeout --kill-after=5s 15s podman logs "$server_id" >&2 || true
    fail "Ollama werd niet binnen circa 60 seconden bereikbaar."
}

verify_agent_image() {
    progress "Offline zoekfunctie in agentimage controleren"
    if ! timeout --kill-after=5s 60s podman run --rm --network none \
        --userns=keep-id --user "$(id -u):$(id -g)" \
        --tmpfs /tmp:rw,nosuid,nodev,size=16m -e HOME=/tmp/home \
        --entrypoint sh "$image" -c \
        'mkdir -p "$HOME"; cd "$HOME"; printf "test\n" > search-test.txt; opencode debug rg files | grep -Fx search-test.txt'; then
        fail "Offline zoekfunctie ontbreekt of werkt niet; voer eerst prepare uit."
    fi
}

prepare() {
    progress "Voorbereiding controleren"
    require_engine
    progress "Agentimage bouwen"
    echo "Agentimage bouwen (dit downloadt publieke bouwafhankelijkheden)..."
    timeout --kill-after=30s 1h podman build -t "$image" -f "$dir/Containerfile" "$dir"
    verify_agent_image
    progress "Ollama-image downloaden"
    echo "Ollama-image en model downloaden; er wordt geen projectmap gemount."
    timeout --kill-after=30s 1h podman pull "$ollama_image"
    progress "Modelvolume en Ollama-downloadcontainer voorbereiden"
    local volume_status
    if timeout --kill-after=5s 30s podman volume exists "$volume"; then
        :
    else
        volume_status=$?
        [[ $volume_status == 1 ]] || fail "Modelvolume kon niet worden gecontroleerd."
        timeout --kill-after=5s 30s podman volume create "$volume" >/dev/null
    fi
    server_id=$(timeout --kill-after=10s 90s podman run -d --network pasta --cap-drop=ALL \
        --security-opt=no-new-privileges -v "$volume:/root/.ollama" "$ollama_image")
    progress "Wachten tot de Ollama-downloadcontainer bereikbaar is"
    wait_server
    progress "Lokaal model downloaden of controleren"
    timeout --kill-after=30s 2h podman exec "$server_id" ollama pull "$model"
    progress "Ollama-downloadcontainer opruimen"
    timeout --kill-after=5s 30s podman rm -f "$server_id" >/dev/null
    server_id=
    echo "Voorbereiding voltooid. Start met: bash AI-setup/setup.sh run gpu"
}

run_agent() {
    progress "Agentvereisten en beschikbaar geheugen controleren"
    local mode=${1:-}
    [[ $mode == gpu || $mode == cpu ]] || fail "Kies expliciet: run gpu of run cpu."
    require_engine
    local available_kib
    available_kib=$(awk '$1 == "MemAvailable:" {print $2}' /proc/meminfo)
    [[ $available_kib =~ ^[0-9]+$ ]] || fail "Beschikbaar geheugen kon niet worden bepaald."
    ((available_kib >= 6 * 1024 * 1024)) ||
        fail "Minder dan 6 GiB RAM beschikbaar; sluit programma's en probeer opnieuw."
    timeout --kill-after=5s 30s podman image exists "$image" || fail "Agentimage ontbreekt; voer eerst prepare uit."
    verify_agent_image
    timeout --kill-after=5s 30s podman image exists "$ollama_image" || fail "Ollama-image ontbreekt; voer eerst prepare uit."
    timeout --kill-after=5s 30s podman volume exists "$volume" || fail "Modelvolume ontbreekt; voer eerst prepare uit."

    local -a gpu_args=()
    if [[ $mode == gpu ]]; then
        gpu_args=(--device nvidia.com/gpu=all --security-opt=label=disable)
        progress "NVIDIA-toegang in een container controleren"
        echo "NVIDIA-toegang in een container controleren..."
        timeout --kill-after=10s 60s podman run --rm --network none "${gpu_args[@]}" \
            --entrypoint nvidia-smi "$ollama_image" ||
            fail "GPU-controle mislukt. Controleer NVIDIA CDI; er wordt niet teruggevallen op CPU."
    fi

    session_dir=$(mktemp -d "${TMPDIR:-/tmp}/bat-ai.XXXXXXXX")
    agent_cidfile=$session_dir/agent.cid
    mkdir -- "$session_dir/handoff"
    progress "Lokale Ollama-container starten"
    server_id=$(timeout --kill-after=10s 90s podman run -d --network none --cap-drop=ALL \
        --security-opt=no-new-privileges "${gpu_args[@]}" \
        --memory=6g --memory-swap=6g \
        -e OLLAMA_CONTEXT_LENGTH=16384 -e OLLAMA_NUM_PARALLEL=1 \
        -v "$volume:/root/.ollama" "$ollama_image")
    progress "Wachten tot de lokale Ollama-container bereikbaar is"
    wait_server

    progress "Lokaal model testen"
    echo "Lokaal model testen met 16384 tokens context; dit kan enkele minuten duren..."
    echo "Dit is minder dan Ollama voor coding-agents aanbeveelt."
    if ! timeout --kill-after=30s 20m podman exec "$server_id" \
        ollama run "$model" --think=false "Reply with OK."; then
        timeout --kill-after=5s 15s podman logs --tail 40 "$server_id" >&2 ||
            echo "Waarschuwing: Ollama-log niet beschikbaar." >&2
        fail "Modeltest mislukt; controleer bovenstaande diagnostiek en beschikbaar geheugen."
    fi
    if [[ $mode == gpu ]]; then
        progress "Controleren of het model de GPU gebruikt"
        local processors
        processors=$(timeout 30s podman exec "$server_id" ollama ps)
        printf '%s\n' "$processors"
        [[ $processors == *GPU* ]] || fail "Model draait niet aantoonbaar op de GPU."
    fi

    echo "Agent start zonder internet; maximaal 100 stappen en 12 uur per run."
    echo "De agent kan ALLES in $project aanpassen. Maak vooraf een externe back-up."
    local handoff_instruction='After this iteration, write exactly one of the following words to /run/bat-step/status:
CONTINUE: the step is complete, PROGRESS.md was updated, and another step is ready.
STOP: no eligible next step remains.
BLOCKED: the step cannot be completed safely; record the blocker in PROGRESS.md.
Write the status file using a file-writing tool before ending the session.'
    local deadline=$((SECONDS + 12 * 60 * 60))
    local step remaining id status status_size exit_status progress_before progress_after
    for ((step = 1; step <= 100; step++)); do
        remaining=$((deadline - SECONDS))
        ((remaining > 0)) || fail "De maximale duur van 12 uur is bereikt."
        ((remaining > 3600)) && remaining=3600
        [[ -f $project/PROGRESS.md && ! -L $project/PROGRESS.md ]] ||
            fail "PROGRESS.md ontbreekt of is geen gewoon bestand."
        progress_before=$(sha256sum < "$project/PROGRESS.md")
        progress "Agentsessie $step: één stap; de exacte interne actie is niet zichtbaar"
        timeout --kill-after=30s "${remaining}s" podman run --cidfile "$agent_cidfile" \
                --network "container:$server_id" --userns=keep-id \
                --user "$(id -u):$(id -g)" --cap-drop=ALL \
                --security-opt=no-new-privileges --memory=3g --memory-swap=3g \
                --pids-limit=512 --tmpfs /tmp:rw,nosuid,nodev,size=2g \
                -e HOME=/tmp/home -e CARGO_HOME=/tmp/cargo \
                -e OPENCODE_CONFIG=/config/opencode.json \
                -v "$project:/workspace:rw" -v "$dir:/config:ro" \
                -v "$session_dir/handoff:/run/bat-step:rw" \
                --workdir /workspace "$image" \
                sh -c 'mkdir -p "$HOME" "$CARGO_HOME"; exec opencode run --auto --title bat-agent "$(cat /config/prompt.txt)

$1"' sh "$handoff_instruction" &
        agent_runner_pid=$!
        if wait "$agent_runner_pid"; then
            :
        else
            exit_status=$?
            agent_runner_pid=
            fail "Agentsessie $step is mislukt of verlopen (exitcode $exit_status); er volgt geen nieuwe sessie."
        fi
        agent_runner_pid=

        [[ -s $agent_cidfile ]] || fail "Agentsessie $step heeft geen container-ID vastgelegd."
        id=$(< "$agent_cidfile")
        timeout --kill-after=5s 30s podman rm -f "$id" >/dev/null ||
            fail "Agentsessie $step kon niet worden opgeruimd: $id"
        rm -f -- "$agent_cidfile"

        [[ -f $session_dir/handoff/status && ! -L $session_dir/handoff/status ]] ||
            fail "Agentsessie $step heeft geen geldige overdrachtsstatus vastgelegd."
        status_size=$(wc -c < "$session_dir/handoff/status")
        ((status_size <= 16)) || fail "Overdrachtsstatus van agentsessie $step is te groot."
        status=$(< "$session_dir/handoff/status")
        rm -f -- "$session_dir/handoff/status"
        case $status in
            CONTINUE)
                [[ -f $project/PROGRESS.md && ! -L $project/PROGRESS.md ]] ||
                    fail "PROGRESS.md ontbreekt of is geen gewoon bestand na agentsessie $step."
                progress_after=$(sha256sum < "$project/PROGRESS.md")
                [[ $progress_after != "$progress_before" ]] ||
                    fail "PROGRESS.md is niet bijgewerkt door agentsessie $step; er volgt geen nieuwe sessie."
                echo "Agentsessie $step heeft voortgang gemeld; nieuwe sessie starten."
                ;;
            STOP) echo "Agentsessie $step meldt dat geen volgende stap klaarstaat."; return ;;
            BLOCKED) fail "Agentsessie $step meldt een blokkade; controleer het voortgangsverslag." ;;
            *) fail "Agentsessie $step heeft een ongeldige overdrachtsstatus." ;;
        esac
    done
    fail "De limiet van 100 agentsessies is bereikt; controleer het voortgangsverslag."
}

start_progress
case ${1:-} in
    start)
        [[ $# == 2 ]] || fail "Gebruik: start gpu|cpu"
        install_host "$2"
        prepare
        backup_project
        run_agent "$2"
        ;;
    install) [[ $# == 2 ]] || fail "Gebruik: install gpu|cpu"; install_host "$2" ;;
    prepare) [[ $# == 1 ]] || fail "Gebruik: prepare"; prepare ;;
    run) [[ $# == 2 ]] || fail "Gebruik: run gpu|cpu"; run_agent "$2" ;;
    *) echo "Gebruik: bash AI-setup/setup.sh {start gpu|start cpu|install gpu|install cpu|prepare|run gpu|run cpu}" >&2; exit 2 ;;
esac
