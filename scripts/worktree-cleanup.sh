#!/usr/bin/env bash
# Removes every worktree except the main checkout. Dry run by default: prints
# what would be removed. Pass --write to actually remove them.
set -euo pipefail

cd "$(dirname "$0")/.."

write=false
for arg in "$@"; do
  case "$arg" in
    --write) write=true ;;
    *) echo "error: unknown argument '$arg' (only --write is accepted)" >&2; exit 1 ;;
  esac
done

main_path="$(git rev-parse --show-toplevel)"

# git worktree list --porcelain emits one "worktree <path>" line per worktree,
# the first of which is always the main checkout.
mapfile -t paths < <(git worktree list --porcelain | awk '/^worktree /{print $2}')

removed=0
for path in "${paths[@]}"; do
  if [ "$path" = "$main_path" ]; then
    continue
  fi
  if [ "$write" = true ]; then
    echo "removing: $path"
    git worktree remove --force "$path"
  else
    echo "would remove: $path"
  fi
  removed=$((removed + 1))
done

if [ "$removed" -eq 0 ]; then
  echo "no worktrees to remove (only the main checkout exists)"
elif [ "$write" = false ]; then
  echo
  echo "dry run: $removed worktree(s) would be removed. Rerun with --write to actually remove them."
  echo "note: this does not delete the branches those worktrees were on."
fi
