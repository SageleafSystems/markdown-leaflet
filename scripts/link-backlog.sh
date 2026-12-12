#!/usr/bin/env bash
# Symlinks .backlog/ in a worktree to the standalone markdown-leaflet.backlog repo,
# so every worktree (main checkout, Claude Code worktrees, manual ones) shares one
# backlog instead of each holding its own stale copy. Idempotent: safe to rerun.
set -euo pipefail

# Fixed location of the standalone backlog repo. Update here if it ever moves.
BACKLOG_TARGET="/home/robertx/code.src/sageleafsystems/markdown-leaflet/markdown-leaflet.backlog/backlog"

worktree_root="${1:-$(pwd)}"
link_path="$worktree_root/.backlog"

if [ ! -d "$BACKLOG_TARGET" ]; then
  echo "error: backlog repo not found at $BACKLOG_TARGET" >&2
  exit 1
fi

if [ -L "$link_path" ]; then
  current_target="$(readlink -f "$link_path")"
  expected_target="$(readlink -f "$BACKLOG_TARGET")"
  if [ "$current_target" = "$expected_target" ]; then
    echo "ok: $link_path already links to $BACKLOG_TARGET"
    exit 0
  fi
  echo "error: $link_path is a symlink to $current_target, not $BACKLOG_TARGET; remove it manually first" >&2
  exit 1
fi

if [ -e "$link_path" ]; then
  echo "error: $link_path exists and is not a symlink (a real .backlog/ directory, likely stale); remove or back it up manually first" >&2
  exit 1
fi

ln -s "$BACKLOG_TARGET" "$link_path"
echo "linked: $link_path -> $BACKLOG_TARGET"
