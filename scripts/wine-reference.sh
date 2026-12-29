#!/usr/bin/env bash
# Reference evidence from `wine cmd` for behavior that the documentation leaves
# unclear. Without arguments it compares every case in tests/reference with its
# recorded output. With FILE.bat it prints what wine does with that file.
set -euo pipefail

cases="$(cd "$(dirname "$0")/.." && pwd)/tests/reference"
directory=$(mktemp -d)
export WINEPREFIX="$directory/prefix" WINEDEBUG=-all DISPLAY= WAYLAND_DISPLAY=
# Some distributions keep wineserver outside PATH.
wineserver=$(command -v wineserver || echo /usr/lib/x86_64-linux-gnu/wine/wineserver)

# The server writes into the prefix until it has stopped. Stopping fails when it
# already has, which is fine.
cleanup() {
    "$wineserver" -k 2>/dev/null || true
    "$wineserver" -w 2>/dev/null || true
    rm -rf "$directory"
}
trap cleanup EXIT

run() {
    cp "$cases"/* "$directory/" || return 125
    cp "$1" "$directory/" || return 125
    local status=0
    (cd "$directory" || exit 125; timeout 150 wine cmd /c "${1##*/}" </dev/null) \
        >"$directory/wine-raw-output" || status=$?
    tr -d '\r' <"$directory/wine-raw-output" || return 125
    return "$status"
}

wine --version
if [[ $# -gt 0 ]]; then
    run "$1"
    exit
fi
failed=0
for case in "$cases"/*.bat; do
    echo "== ${case##*/}"
    expected=0
    status_file="${case%.bat}.status"
    if [[ -f $status_file ]]; then
        expected=$(<"$status_file")
    fi
    if [[ ! $expected =~ ^(0|[1-9][0-9]{0,2})$ ]] || (( expected >= 124 )); then
        echo "Invalid expected status in $status_file (allowed: 0-123)" >&2
        failed=1
        continue
    fi
    status=0
    run "$case" >"$directory/wine-comparison-output" || status=$?
    if (( status >= 124 )); then
        echo "Wine failed or timed out with status $status" >&2
        failed=1
    elif (( status != expected )); then
        echo "Expected status $expected, got $status" >&2
        failed=1
    fi
    diff --strip-trailing-cr "${case%.bat}.out" "$directory/wine-comparison-output" || failed=1
done
exit "$failed"
