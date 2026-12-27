#!/usr/bin/env bash
# Builds a scratch git repo with every per-file git status the file nav's gutter needs to show
# (STORY-077): staged/unstaged/both modified, added, renamed, deleted, untracked, and a merge
# conflict, nested a couple of folders deep so folder rollup is visible too.
#
# usage: scripts/demo-git-status.sh [out_dir]
#   out_dir defaults to a fresh dir under $TMPDIR (or /tmp).
#
# Open the printed path with:
#   cargo run -- <out_dir>
set -euo pipefail

out_dir="${1:-$(mktemp -d "${TMPDIR:-/tmp}/markdown-leaflet-git-demo.XXXXXX")}"
rm -rf -- "$out_dir"
mkdir -p -- "$out_dir/docs" "$out_dir/notes/sub" "$out_dir/clean-folder"
cd -- "$out_dir"

git init -q
git config user.email demo@example.com
git config user.name "Git Status Demo"

# A first commit so every change below has something to diff against.
printf '# Readme\n' > README.md
printf '# Guide\n' > docs/guide.md
printf '# Mixed\n' > docs/mixed.md
printf '# Old name\n' > notes/old-name.md
printf '# Gone\n' > notes/gone.md
printf '# Conflicted\n' > notes/conflicted.md
printf '# Clean\n' > clean-folder/clean.md
git add -A
git commit -q -m "initial commit"

# Conflicted (red warning triangle, right slot only, alone): notes/conflicted.md. Done first,
# and left unresolved, so the later staged/unstaged edits below (committed nowhere, just staged
# or left dirty) aren't swept into this branch's commits.
git checkout -q -b demo-side
printf '# Conflicted\nside branch\n' > notes/conflicted.md
git commit -q -am "side: edit conflicted.md"
git checkout -q main
printf '# Conflicted\nmain branch\n' > notes/conflicted.md
git commit -q -am "main: edit conflicted.md"
# --no-ff: this host's global merge.ff=only would otherwise refuse the (correctly) diverging
# histories above instead of leaving the expected conflict.
git merge -q --no-ff --no-edit demo-side || true
git branch -q -D demo-side

# Staged modified (green pencil, left slot): README.md
printf '# Readme\nstaged change\n' > README.md
git add README.md

# Unstaged modified (red pencil, right slot): docs/guide.md
printf '# Guide\nunstaged change\n' > docs/guide.md

# Both: staged modify + unstaged delete, same path (pencil left, minus right): docs/mixed.md
printf '# Mixed\nstaged change\n' > docs/mixed.md
git add docs/mixed.md
rm docs/mixed.md

# Staged added (green plus, left slot): docs/added.md
printf '# Added\n' > docs/added.md
git add docs/added.md

# Staged renamed (green arrow, left slot): notes/old-name.md -> notes/new-name.md
git mv notes/old-name.md notes/new-name.md

# Staged deleted (green minus, left slot; no row of its own, but its folder still rolls up):
# notes/gone.md
git rm -q notes/gone.md

# Untracked (red question mark, right slot only): docs/untracked.md
printf '# Untracked\n' > docs/untracked.md

# clean-folder/clean.md and its folder are untouched, for contrast: no gutter, no dot.

echo "Demo repo ready at: $out_dir"
echo "Open it with: cargo run -- '$out_dir'"
git -C "$out_dir" status
