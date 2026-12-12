#!/usr/bin/env bash
# Wraps `git worktree add` for this repo: creates the worktree under
# .claude/worktrees/<name> on branch worktree-<name> (matching the convention
# Claude Code's own EnterWorktree tool uses), then links .backlog/ into it via
# link-backlog.sh. Use this for worktrees you create by hand; a worktree made
# through EnterWorktree still needs link-backlog.sh run inside it afterward,
# since that tool creates it independently of this script.
set -euo pipefail

cd "$(dirname "$0")/.."

name="${1:?usage: worktree-add.sh <name> [base-ref]}"
base_ref="${2:-origin/main}"

worktree_path=".claude/worktrees/$name"
branch="worktree-$name"

if [ -e "$worktree_path" ]; then
  echo "error: $worktree_path already exists" >&2
  exit 1
fi

git worktree add --no-track -b "$branch" "$worktree_path" "$base_ref"
./scripts/link-backlog.sh "$worktree_path"

echo "worktree ready: $worktree_path (branch $branch)"
