#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

usage() {
  printf 'Usage: %s DESTINATION\n' "$0" >&2
  printf 'Create a local public Git repository from committed source.\n' >&2
}

if [[ $# -ne 1 ]]; then
  usage
  exit 2
fi

source_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
destination=$1
parent=$(dirname "$destination")
name=$(basename "$destination")

if [[ ! -d "$parent" || "$name" == . || "$name" == .. ]]; then
  printf 'Destination parent must exist, and destination must name a new directory.\n' >&2
  exit 2
fi

parent=$(cd "$parent" && pwd -P)
destination="$parent/$name"

if [[ -e "$destination" || -L "$destination" ]]; then
  printf 'Destination already exists: %s\n' "$destination" >&2
  exit 2
fi

case "$destination/" in
  "$source_dir/"*)
    printf 'Destination must be outside the source repository.\n' >&2
    exit 2
    ;;
esac

if [[ -n $(git -C "$source_dir" status --porcelain=v1 --untracked-files=all) ]]; then
  printf 'Commit or remove source changes before building a snapshot.\n' >&2
  exit 1
fi

# This allowlist is the publication boundary. Review additions before including them.
public_files=(
  .editorconfig
  .github/dependabot.yml
  .github/workflows/ci.yml
  .gitignore
  AGENTS.md
  assets/brand/README.md
  assets/brand/markdown-preview-icon.png
  assets/brand/markdown-preview-icon.svg
  assets/brand/markdown-preview-icon.vectorcraft
  assets/brand/markdown-preview-logo.png
  assets/brand/markdown-preview-logo.svg
  assets/brand/markdown-preview-logo.vectorcraft
  CONTRIBUTING.md
  Cargo.lock
  Cargo.toml
  deny.toml
  rust-toolchain.toml
  LICENSE
  docs/DESIGN.md
  README.md
  docs/ROADMAP.md
  SECURITY.md
  docs/ARCHITECTURE.md
  docs/MANUAL_TEST.md
  src/app/message.rs
  src/app/mod.rs
  src/app/state.rs
  src/app/view/dialog.rs
  src/app/view/document.rs
  src/app/view/folder_panes.rs
  src/app/view/gutters.rs
  src/app/view/menu.rs
  src/app/view/mod.rs
  src/app/view/panels.rs
  src/app/view/toolbar.rs
  src/app/subscription.rs
  src/app/update/files.rs
  src/app/update/find.rs
  src/app/update/gutters.rs
  src/app/update/keyboard.rs
  src/app/update/menu.rs
  src/app/update/mod.rs
  src/app/update/navigation.rs
  src/actions.rs
  src/config/mod.rs
  src/config/palette.rs
  src/domain/document.rs
  src/domain/editors.rs
  src/domain/find.rs
  src/domain/folder.rs
  src/gutter/mod.rs
  src/gutter/resize.rs
  src/ui/icons.rs
  src/main.rs
  src/platform/dialogs.rs
  src/platform/mod.rs
  src/platform/native_menu.rs
  src/platform/opener.rs
  src/domain/outline.rs
  src/ui/press_area.rs
  src/domain/recent.rs
  src/ui/find_viewer.rs
  src/ui/locate_heading.rs
  src/ui/mod.rs
  src/ui/theme.rs
  src/domain/mod.rs
  src/domain/walk.rs
  src/domain/workspace.rs
)

for file in "${public_files[@]}"; do
  if ! git -C "$source_dir" cat-file -e "HEAD:$file"; then
    printf 'Allowlisted file is missing from HEAD: %s\n' "$file" >&2
    exit 1
  fi
done

staging=$(mktemp -d "$parent/.markdown-preview-snapshot.XXXXXXXX")
trap 'if [[ -d "$staging" ]]; then rm -rf -- "$staging"; fi' EXIT

git -C "$source_dir" archive --format=tar HEAD "${public_files[@]}" | tar -xf - -C "$staging"
git -C "$staging" init -q -b main
git -C "$staging" add -- "${public_files[@]}"
git -C "$staging" diff --cached --check
git -C "$staging" commit -q -m 'feat: initial markdown preview source snapshot'
mv -- "$staging" "$destination"

printf 'Public snapshot: %s\n' "$destination"
printf 'Source commit: %s\n' "$(git -C "$source_dir" rev-parse --short HEAD)"
printf 'Snapshot commit: %s\n' "$(git -C "$destination" rev-parse --short HEAD)"
printf 'Included files: %s\n' "${#public_files[@]}"
