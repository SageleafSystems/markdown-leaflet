#!/usr/bin/env bash
# Reclaims disk space from gitignored, regenerable build output. Dry run by
# default: prints what would be removed and its size. Pass --write to
# actually remove it.
#
#   scripts/clean.sh            # show what would be freed
#   scripts/clean.sh --write    # actually free it
#
# Targets:
#   target/                      cargo build output (debug, release, and any
#                                 cross-compile target dirs). cargo regenerates
#                                 it on the next build; losing it only costs a
#                                 non-incremental rebuild.
#   .claude/release-test-repo/   a scratch clone of markdown-leaflet-tests used
#                                 for manual release testing. Re-clone it if you
#                                 need it again.
set -euo pipefail

cd "$(dirname "$0")/.."

write=false
for arg in "$@"; do
  case "$arg" in
    --write) write=true ;;
    *) echo "error: unknown argument '$arg' (only --write is accepted)" >&2; exit 1 ;;
  esac
done

targets=(
  target
  .claude/release-test-repo
)

freed=0
for path in "${targets[@]}"; do
  if [ ! -e "$path" ]; then
    continue
  fi
  size=$(du -sh "$path" 2>/dev/null | cut -f1)
  if [ "$write" = true ]; then
    echo "removing: $path ($size)"
    rm -rf "$path"
  else
    echo "would remove: $path ($size)"
  fi
  freed=$((freed + 1))
done

if [ "$freed" -eq 0 ]; then
  echo "nothing to clean"
elif [ "$write" = false ]; then
  echo
  echo "dry run: rerun with --write to actually remove the above."
fi
