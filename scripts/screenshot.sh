#!/usr/bin/env bash
# Builds the app, launches it, and captures a screenshot.
#
# usage: scripts/screenshot.sh [out.png] [wait_secs]
# LEAFLET_ARGS: extra app arguments, shell-quoted.
# LEAFLET_WORKSPACE: a host folder to open as the workspace (e.g. a repo from
#   scripts/demo-git-status.sh). On Linux this is mounted read-write into the
#   container at /workspace (git needs to write into .git/index on `git add`
#   etc., so a demo repo you want to keep poking at should be read-write);
#   its path replaces any literal "/workspace" in LEAFLET_ARGS, or is appended
#   as the final argument when LEAFLET_ARGS has none. On macOS it is used as
#   given, no container involved.
#
# Linux: headless Sway compositor inside a Podman container, captured with grim.
# A nested headless compositor run directly on the host can disrupt the real
# GNOME session (observed: it logged the user out, likely by grabbing the
# seat/VT). The container gives the nested compositor its own seat namespace
# instead, so it can't touch the host session. GNOME's own screenshot/screencast
# D-Bus APIs aren't usable for agents either way, since they require an
# interactive consent dialog.
#
# macOS: not headless. A window opens on the real desktop (containers only run
# the Linux build) and screencapture grabs just that window, title bar included,
# global menu bar excluded. Needs an unlocked session, and Screen Recording
# access for the terminal running this.
set -euo pipefail

cd "$(dirname "$0")/.."

out="${1:-screenshot.png}"
wait_secs="${2:-2}"

capture_linux() {
  local image=markdown-leaflet-screenshot
  local -a mount_args=()
  local app_args="${LEAFLET_ARGS:-}"

  if [[ -n "${LEAFLET_WORKSPACE:-}" ]]; then
    mount_args+=(-v "$(readlink -f -- "$LEAFLET_WORKSPACE"):/workspace:Z")
    if [[ "$app_args" == *"/workspace"* ]]; then
      : # already references the mount point
    elif [[ -z "$app_args" ]]; then
      app_args="/workspace"
    else
      app_args="$app_args /workspace"
    fi
  fi

  podman build -q -t "$image" -f scripts/screenshot.containerfile scripts >&2

  podman run --rm --cap-add=sys_nice \
    -v "$PWD/target/debug/$binary:/work/$binary:ro,Z" \
    -v "$(dirname -- "$out_abs"):/out:Z" \
    "${mount_args[@]}" \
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
      "./'"$binary"'" '"$app_args"' &
      app_pid=$!
      sleep '"$wait_secs"'
      grim "/out/'"$(basename -- "$out_abs")"'"
      kill "$app_pid" 2>/dev/null || true
    '
}

# Prints the id of the first normal window owned by $1, waiting up to 10s.
macos_window_id() {
  APP_PID="$1" swift -e '
    import CoreGraphics
    import Foundation
    let pid = Int(ProcessInfo.processInfo.environment["APP_PID"]!)!
    for _ in 0..<100 {
      let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as! [[String: Any]]
      if let window = windows.first(where: {
        $0[kCGWindowOwnerPID as String] as? Int == pid && $0[kCGWindowLayer as String] as? Int == 0
      }) {
        print(window[kCGWindowNumber as String]!)
        exit(0)
      }
      usleep(100_000)
    }
    exit(1)
  '
}

capture_macos() {
  local window_id args

  # Same quoting rules as the Linux path, which splices into a shell command.
  eval "args=(${LEAFLET_ARGS:-})"
  if [[ -n "${LEAFLET_WORKSPACE:-}" ]]; then
    args+=("$LEAFLET_WORKSPACE")
  fi

  # Globals: the EXIT trap outlives this function.
  app_pid=""
  # Throwaway HOME: the run can't read or overwrite real config and recent files.
  app_home=$(mktemp -d)
  trap '[[ -z "$app_pid" ]] || kill "$app_pid" 2>/dev/null || true; rm -rf "$app_home"' EXIT

  HOME="$app_home" "target/debug/$binary" ${args[@]+"${args[@]}"} >&2 &
  app_pid=$!

  if ! window_id=$(macos_window_id "$app_pid"); then
    echo "error: no window from $binary after 10s" >&2
    exit 1
  fi
  sleep "$wait_secs"
  screencapture -x -o -l "$window_id" "$out_abs"
}

os=$(uname -s)
case "$os" in
  Linux) ;;
  Darwin)
    # Fail before the build, not after.
    if ! swift -e 'import CoreGraphics; import Foundation; exit(CGPreflightScreenCaptureAccess() ? 0 : 1)'; then
      echo "error: no Screen Recording access. Grant it to your terminal in System Settings >" \
        "Privacy & Security > Screen & System Audio Recording, then restart the terminal." >&2
      exit 1
    fi
    ;;
  *)
    echo "error: unsupported OS: $os" >&2
    exit 1
    ;;
esac

binary=$(cargo metadata --no-deps --format-version 1 \
  | jq -r '.packages[0].targets[] | select(.kind == ["bin"]) | .name' | head -1)
binary="${binary:-markdown-leaflet}"

cargo build --locked --bin "$binary" >&2

out_abs=$(readlink -f -- "$(dirname -- "$out")")/$(basename -- "$out")

case "$os" in
  Linux) capture_linux ;;
  Darwin) capture_macos ;;
esac

echo "wrote $out_abs" >&2
