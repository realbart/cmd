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
    cp "$cases"/* "$directory/"
    cp "$1" "$directory/"
    (cd "$directory" && timeout 150 wine cmd /c "${1##*/}" </dev/null | tr -d '\r')
}

wine --version
if [[ $# -gt 0 ]]; then
    run "$1"
    exit
fi
failed=0
for case in "$cases"/*.bat; do
    echo "== ${case##*/}"
    diff --strip-trailing-cr "${case%.bat}.out" <(run "$case") || failed=1
done
exit "$failed"
