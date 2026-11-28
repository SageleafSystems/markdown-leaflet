#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds an RPM package with cargo-generate-rpm, using the metadata under
# [package.metadata.generate-rpm] in Cargo.toml (binary, desktop entry, icons, and
# runtime library dependencies for Fedora/openSUSE).
#
#   scripts/bundle-linux-rpm.sh    build and verify target/generate-rpm/markdown-leaflet-<version>-1.x86_64.rpm
#
# Requires `cargo install cargo-generate-rpm` on PATH.
set -euo pipefail

if [[ "$(uname -s)" != Linux ]]; then
  printf 'This script builds an RPM package and must run on Linux.\n' >&2
  exit 1
fi

source_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
cd "$source_dir"

if ! command -v cargo-generate-rpm >/dev/null; then
  printf 'cargo-generate-rpm is not installed. Run: cargo install cargo-generate-rpm\n' >&2
  exit 1
fi

binary_name=markdown-leaflet

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
if [[ -z $version ]]; then
  printf 'Could not read the version from Cargo.toml.\n' >&2
  exit 1
fi

printf 'Building %s %s (release binary)\n' "$binary_name" "$version"
cargo build --release --locked

printf 'Building %s %s (.rpm)\n' "$binary_name" "$version"
# RPM version strings may not contain a hyphen, so a semver pre-release (0.1.0-alpha.2)
# is passed to rpm as 0.1.0~alpha.2; the tilde sorts a pre-release before its final
# release, same convention as the .deb build.
rpm_version=${version/-/\~}
cargo generate-rpm --set-metadata "version=\"$rpm_version\""

artifact="$source_dir/target/generate-rpm/${binary_name}-${rpm_version}-1.x86_64.rpm"
if [[ ! -f "$artifact" ]]; then
  printf '.rpm was not produced at %s\n' "$artifact" >&2
  exit 1
fi
artifact_size=$(stat -c %s "$artifact")
if ((artifact_size < 1000000)); then
  printf '.rpm looks too small (%s bytes).\n' "$artifact_size" >&2
  exit 1
fi
sha256sum "$artifact" >"$artifact.sha256"
printf 'RPM package: %s\n' "$artifact"
printf 'Checksum: %s.sha256\n' "$artifact"
