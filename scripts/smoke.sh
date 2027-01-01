#!/usr/bin/env bash
# Starts the application on a virtual display and fails unless it draws.
# Usage: scripts/smoke.sh [BINARY]. Needs Xvfb, scrot and python3.
set -euo pipefail

binary=${1:-target/release/orbitcalc}
work=$(mktemp -d)
pids=()
cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT

# Xvfb picks a free display and writes its number once it is ready.
Xvfb -displayfd 3 -screen 0 1280x800x24 3>"$work/display" >/dev/null 2>&1 &
pids+=($!)
for _ in $(seq 50); do [ -s "$work/display" ] && break; sleep 0.2; done
export DISPLAY=":$(cat "$work/display")"
unset WAYLAND_DISPLAY
export XDG_DATA_HOME="$work/data"

"$binary" >"$work/log" 2>&1 &
app=$!
pids+=("$app")

# An empty screen has one colour; the interface, with its text, has hundreds.
colours=0
for _ in $(seq 60); do
    sleep 1
    kill -0 "$app" 2>/dev/null || break
    scrot -o "$work/screen.ppm"
    colours=$(python3 -I - "$work/screen.ppm" <<'PY'
import sys
data = open(sys.argv[1], "rb").read()
# P6, size and maximum, each on its own line (comments aside), then RGB bytes.
fields, at = [], 0
while len(fields) < 4:
    end = data.index(b"\n", at)
    line = data[at:end]
    at = end + 1
    if not line.startswith(b"#"):
        fields += line.split()
print(len({data[i:i + 3] for i in range(at, len(data), 3)}))
PY
    )
    if [ "$colours" -gt 50 ]; then
        echo "The application drew its interface ($colours colours)."
        exit 0
    fi
done
echo "The application did not draw ($colours colours). Its output:" >&2
cat "$work/log" >&2
exit 1
