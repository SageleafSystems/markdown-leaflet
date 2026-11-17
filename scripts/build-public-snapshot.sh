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

# Everything tracked is published except what matches this denylist: maintainer notes, plans and
# specs, agent settings, and this script. A new tracked file ships by default, so review
# `git ls-files` for anything private before publishing; add a pattern here to keep it out.
excluded='^(LEDGER\.md|scripts/build-public-snapshot\.sh)$|^\.claude/|^docs/internal/|^docs/prototype/|^docs/New Folder/|^docs/(REFACTOR_PLAN|KEYBINDINGS_PLAN|GUTTER_RESIZE_SPEC)\.md$|^docs/(nav-history|new-item-naming)\.spec\.md$'

public_files=()
while IFS= read -r -d '' file; do
  if [[ ! $file =~ $excluded ]]; then
    public_files+=("$file")
  fi
done < <(git -C "$source_dir" ls-files -z)

if [[ ${#public_files[@]} -eq 0 ]]; then
  printf 'No files to publish.\n' >&2
  exit 1
fi

staging=$(mktemp -d "$parent/.markdown-leaflet-snapshot.XXXXXXXX")
trap 'if [[ -d "$staging" ]]; then rm -rf -- "$staging"; fi' EXIT

git -C "$source_dir" archive --format=tar HEAD "${public_files[@]}" | tar -xf - -C "$staging"
git -C "$staging" init -q -b main
git -C "$staging" add -- "${public_files[@]}"
# Assets, the generated changelog, and test fixtures (some intentionally carry trailing
# whitespace or tabs to test preservation) are verbatim; check whitespace in the rest.
git -C "$staging" diff --cached --check -- . ':(exclude)assets' ':(exclude)CHANGELOG.md' ':(exclude)tests/fixtures'
git -C "$staging" commit -q -m 'feat: initial markdown preview source snapshot'
mv -- "$staging" "$destination"

printf 'Public snapshot: %s\n' "$destination"
printf 'Source commit: %s\n' "$(git -C "$source_dir" rev-parse --short HEAD)"
printf 'Snapshot commit: %s\n' "$(git -C "$destination" rev-parse --short HEAD)"
printf 'Included files: %s\n' "${#public_files[@]}"
