#!/usr/bin/env bash
# Builds the app on the host, then launches it under a headless Sway
# compositor inside a Podman container and captures a screenshot with grim.
#
# A nested headless compositor run directly on the host can disrupt the
# real GNOME session (observed: it logged the user out, likely by grabbing
# the seat/VT). The container gives the nested compositor its own seat
# namespace instead, so it can't touch the host session. GNOME's own
# screenshot/screencast D-Bus APIs aren't usable for agents either way,
# since they require an interactive consent dialog.
set -euo pipefail

cd "$(dirname "$0")/.."

out="${1:-screenshot.png}"
wait_secs="${2:-2}"
image=markdown-leaflet-screenshot

binary=$(cargo metadata --no-deps --format-version 1 \
  | jq -r '.packages[0].targets[] | select(.kind == ["bin"]) | .name' | head -1)
binary="${binary:-markdown-leaflet}"

cargo build --locked --bin "$binary" >&2

podman build -q -t "$image" -f scripts/screenshot.containerfile scripts >&2

out_abs=$(readlink -f -- "$(dirname -- "$out")")/$(basename -- "$out")
leaflet_args=("${LEAFLET_ARGS[@]:-}")

podman run --rm --cap-add=sys_nice \
  -v "$PWD/target/debug/$binary:/work/$binary:ro,Z" \
  -v "$(dirname -- "$out_abs"):/out:Z" \
  "$image" \
  bash -c '
    set -euo pipefail
    sway > /tmp/sway.log 2>&1 &
    sway_pid=$!
    trap "kill \$sway_pid 2>/dev/null || true" EXIT
    for _ in $(seq 1 50); do
      [[ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]] && break
      sleep 0.1
    done
    "./'"$binary"'" '"${leaflet_args[*]}"' &
    app_pid=$!
    sleep '"$wait_secs"'
    grim "/out/'"$(basename -- "$out_abs")"'"
    kill "$app_pid" 2>/dev/null || true
  '

echo "wrote $out_abs" >&2
