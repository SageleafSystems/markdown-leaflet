#!/usr/bin/env bash
# Removes every worktree except the main checkout. Dry run by default: prints
# what would be removed. Pass --write to actually remove them, --branch to
# also force-delete the branch each removed worktree was on (skipped for a
# detached worktree, which has no branch), and -i/--interactive to confirm
# each removal with a y/N prompt instead of removing all of them unattended.
set -euo pipefail

cd "$(dirname "$0")/.."

write=false
drop_branch=false
interactive=false
for arg in "$@"; do
  case "$arg" in
    --write) write=true ;;
    --branch) drop_branch=true ;;
    -i|--interactive) interactive=true ;;
    *) echo "error: unknown argument '$arg' (only --write, --branch and -i/--interactive are accepted)" >&2; exit 1 ;;
  esac
done

main_path="$(git rev-parse --show-toplevel)"

# git worktree list --porcelain emits one block per worktree: a "worktree <path>"
# line, then "HEAD <sha>", then either "branch refs/heads/<name>" or "detached",
# separated by blank lines. The first block is always the main checkout.
path=""
branch=""
removed=0

process_block() {
  if [ -z "$path" ] || [ "$path" = "$main_path" ]; then
    return
  fi
  if [ "$write" = true ]; then
    if [ "$interactive" = true ]; then
      prompt="Remove $path"
      if [ "$drop_branch" = true ] && [ -n "$branch" ]; then
        prompt="$prompt (and branch $branch)"
      fi
      read -r -p "$prompt? [y/N] " answer < /dev/tty
      case "$answer" in
        y|Y|yes|YES) ;;
        *) echo "skipped: $path"; return ;;
      esac
    fi
    echo "removing: $path"
    git worktree remove --force "$path"
    if [ "$drop_branch" = true ] && [ -n "$branch" ]; then
      echo "deleting branch: $branch"
      git branch -D "$branch"
    fi
  else
    if [ "$drop_branch" = true ] && [ -n "$branch" ]; then
      echo "would remove: $path (and branch $branch)"
    else
      echo "would remove: $path"
    fi
  fi
  removed=$((removed + 1))
}

while IFS= read -r line; do
  case "$line" in
    "worktree "*) path="${line#worktree }"; branch="" ;;
    "branch "*) branch="${line#branch refs/heads/}" ;;
    "") process_block ;;
  esac
done < <(git worktree list --porcelain)

if [ "$removed" -eq 0 ]; then
  echo "no worktrees to remove (only the main checkout exists)"
elif [ "$write" = false ]; then
  echo
  echo "dry run: $removed worktree(s) would be removed. Rerun with --write to actually remove them."
  if [ "$drop_branch" = false ]; then
    echo "note: this does not delete the branches those worktrees were on. Add --branch to also delete them."
  fi
fi
