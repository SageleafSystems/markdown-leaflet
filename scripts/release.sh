#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Plans and, on confirmation, cuts a release: bumps Cargo.toml, regenerates
# CHANGELOG.md, commits, and tags. Dry run by default; nothing is written,
# committed, or pushed until --write is passed, and pushing itself needs a
# separate confirmation (or --yes) even then.
#
#   scripts/release.sh patch               # plan a patch bump, change nothing
#   scripts/release.sh minor --write       # bump minor, commit, tag; ask before pushing
#   scripts/release.sh alpha --write       # bump/advance the -alpha.N suffix
#   scripts/release.sh manual 0.2.0 --write
#   scripts/release.sh tag --write         # tag the current Cargo.toml version as-is
#   scripts/release.sh patch --write --yes # skip the push confirmation
#
# Does not build artifacts itself: pushing the tag to github triggers
# .github/workflows/release.yml, which builds on GitHub-hosted runners, publishes
# the GitHub release with the Windows and Linux packages, then attaches the .dmgs.
# See the CI workflow for release verification.
set -euo pipefail

source_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
cd "$source_dir"

usage() {
  sed -n '2,20p' "$0" | sed 's/^# \?//'
}

mode=${1:-}
case "$mode" in
patch | minor | alpha | tag) shift ;;
manual)
  shift
  manual_version=${1:-}
  if [[ -z $manual_version ]]; then
    printf 'manual mode needs a version: scripts/release.sh manual 0.2.0\n' >&2
    exit 2
  fi
  shift
  ;;
*)
  usage >&2
  exit 2
  ;;
esac

write=0
yes=0
for arg in "$@"; do
  case "$arg" in
  --write) write=1 ;;
  --yes) yes=1 ;;
  *)
    printf 'Unknown argument: %s\n' "$arg" >&2
    exit 2
    ;;
  esac
done

semver_re='^[0-9]+\.[0-9]+\.[0-9]+(-[A-Za-z0-9.]+)?$'

current_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
if [[ -z $current_version ]]; then
  printf 'Could not read the version from Cargo.toml.\n' >&2
  exit 1
fi

core=${current_version%%-*}
IFS=. read -r major minor patch <<<"$core"
prerelease=""
[[ $current_version == *-* ]] && prerelease=${current_version#*-}

case "$mode" in
patch)
  new_version="$major.$((minor)).$((patch + 1))"
  ;;
minor)
  new_version="$major.$((minor + 1)).0"
  ;;
alpha)
  if [[ $prerelease =~ ^alpha\.([0-9]+)$ ]]; then
    new_version="$major.$minor.$patch-alpha.$((BASH_REMATCH[1] + 1))"
  else
    new_version="$major.$((minor)).$((patch + 1))-alpha.1"
  fi
  ;;
manual)
  new_version=$manual_version
  ;;
tag)
  new_version=$current_version
  ;;
esac

if [[ ! $new_version =~ $semver_re ]]; then
  printf 'Not a valid version: %s\n' "$new_version" >&2
  exit 1
fi

new_tag="v$new_version"

tag_status() {
  local tag=$1 where=()
  git rev-parse -q --verify "refs/tags/$tag" >/dev/null && where+=(local)
  local spinner='|/-\\' spinner_index=0
  git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null 2>&1 &
  local lookup_pid=$!
  printf 'Checking remote tag %s ' "$tag" >&2
  while kill -0 "$lookup_pid" 2>/dev/null; do
    printf '\rChecking remote tag %s %s' "$tag" "${spinner:spinner_index++%${#spinner}:1}" >&2
    sleep 0.1
  done
  if wait "$lookup_pid"; then
    where+=(origin)
  fi
  printf '\rChecking remote tag %s done.\n' "$tag" >&2
  if ((${#where[@]} > 0)); then
    printf ' (exists: %s)' "${where[*]}"
  fi
}

printf '\n\nRelease plan\n'
printf '  mode:            %s\n' "$mode"
printf '  current version: %s\n' "$current_version"
printf '  new version:     %s\n' "$new_version"
printf '  tag:             %s%s\n' "$new_tag" "$(tag_status "$new_tag")"

if ((write == 0)); then
  release_notes=$(git cliff --unreleased --tag "$new_tag" --strip all)
  printf '\n----------------------------------------\n'
  printf 'Changelog additions for %s\n' "$new_tag"
  printf '%s\n' '----------------------------------------'
  if grep -q '^- ' <<<"$release_notes"; then
    printf '%s\n' "$release_notes"
  else
    printf '  No changelog entries.\n'
  fi
  printf '\n[DRY RUN] Pass --write to apply.\n\n'
  exit 0
fi

branch=$(git rev-parse --abbrev-ref HEAD)
if [[ $branch != main ]]; then
  printf 'Not on main (current: %s). Switch to main and retry.\n' "$branch" >&2
  exit 1
fi

if [[ -n $(git status --porcelain=v1 --untracked-files=all) ]]; then
  printf 'Working tree is not clean. Commit or remove changes and retry.\n' >&2
  exit 1
fi

if git rev-parse -q --verify "refs/tags/$new_tag" >/dev/null; then
  printf 'Tag %s already exists locally.\n' "$new_tag" >&2
  exit 1
fi
if git ls-remote --exit-code --tags origin "refs/tags/$new_tag" >/dev/null 2>&1; then
  printf 'Tag %s already exists on origin.\n' "$new_tag" >&2
  exit 1
fi

if [[ $mode != tag ]]; then
  version_tmp=$(mktemp "$source_dir/.Cargo.toml.XXXXXX")
  if ! cp -p Cargo.toml "$version_tmp" || ! awk -v version="$new_version" '
    !updated && /^version = ".*"$/ {
      sub(/^version = ".*"$/, "version = \"" version "\"")
      updated = 1
    }
    { print }
    END { if (!updated) exit 1 }
  ' Cargo.toml >"$version_tmp"; then
    rm -f "$version_tmp"
    printf 'Could not update the version in Cargo.toml.\n' >&2
    exit 1
  fi
  mv "$version_tmp" Cargo.toml
  cargo build
  git cliff --tag "$new_tag" -o CHANGELOG.md
  git add Cargo.toml Cargo.lock CHANGELOG.md
  git commit -m "chore(release): $new_tag"
fi

git tag -a "$new_tag" -m "$new_tag"
printf '\nCommitted and tagged %s.\n' "$new_tag"

if ((yes == 0)); then
  read -r -p "Push commit and tag $new_tag to origin? [y/N] " reply
  [[ $reply =~ ^[Yy]$ ]] || {
    printf 'Not pushed. Push manually with: git push origin main %s\n' "$new_tag"
    exit 0
  }
fi

git push origin main "$new_tag"
printf 'Pushed %s to origin.\n' "$new_tag"
printf 'The tag push to github triggers the release workflow: it builds the\n'
printf 'Windows/Linux packages, publishes the GitHub release, then attaches the .dmgs.\n'
printf 'Watch it with: gh run list --workflow=release.yml\n'
