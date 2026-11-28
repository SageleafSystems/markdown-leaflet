#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds a Debian package with cargo-deb, using the metadata under
# [package.metadata.deb] in Cargo.toml (binary, desktop entry, icons, and runtime
# library dependencies for Debian/Ubuntu).
#
#   scripts/bundle-linux-deb.sh    build and verify target/debian/markdown-leaflet_<version>-1_amd64.deb
#
# Requires `cargo install cargo-deb` on PATH.
set -euo pipefail

if [[ "$(uname -s)" != Linux ]]; then
  printf 'This script builds a Debian package and must run on Linux.\n' >&2
  exit 1
fi

source_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
cd "$source_dir"

if ! command -v cargo-deb >/dev/null; then
  printf 'cargo-deb is not installed. Run: cargo install cargo-deb\n' >&2
  exit 1
fi

binary_name=markdown-leaflet

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
if [[ -z $version ]]; then
  printf 'Could not read the version from Cargo.toml.\n' >&2
  exit 1
fi

printf 'Building %s %s (.deb)\n' "$binary_name" "$version"
cargo deb --locked

# cargo-deb follows Debian version ordering rules and replaces a semver pre-release
# hyphen with a tilde (e.g. 0.1.0-alpha.2 -> 0.1.0~alpha.2) so prereleases sort before
# the final release.
deb_version=${version/-/\~}
artifact="$source_dir/target/debian/${binary_name}_${deb_version}-1_amd64.deb"
if [[ ! -f "$artifact" ]]; then
  printf '.deb was not produced at %s\n' "$artifact" >&2
  exit 1
fi
artifact_size=$(stat -c %s "$artifact")
if ((artifact_size < 1000000)); then
  printf '.deb looks too small (%s bytes).\n' "$artifact_size" >&2
  exit 1
fi
sha256sum "$artifact" >"$artifact.sha256"
printf 'Debian package: %s\n' "$artifact"
printf 'Checksum: %s.sha256\n' "$artifact"
