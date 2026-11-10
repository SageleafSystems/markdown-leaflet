#!/usr/bin/env bash
set -euo pipefail

app_name=markdown-preview-rust
source_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
bin_dir=${PREFIX:-"${HOME:?HOME must be set}/.local"}/bin
installed_binary="$bin_dir/$app_name"

usage() {
  cat <<EOF
Usage: $0 [install|remove|uninstall]

Install the release binary into $installed_binary, or remove that installed copy.
Set PREFIX to change the install prefix (default: ~/.local).
EOF
}

action=${1:-install}
if [[ $# -gt 1 ]]; then
  usage >&2
  exit 2
fi

case "$action" in
  install)
    if [[ -e "$installed_binary" && ! -f "$installed_binary" ]]; then
      printf 'Install target exists and is not a regular file: %s\n' "$installed_binary" >&2
      exit 1
    fi

    cargo build --release --locked --manifest-path "$source_dir/Cargo.toml"
    mkdir -p -- "$bin_dir"

    temporary_binary=$(mktemp "$bin_dir/.$app_name.XXXXXXXX")
    trap 'rm -f -- "$temporary_binary"' EXIT
    install -m 755 "$source_dir/target/release/$app_name" "$temporary_binary"
    mv -f -- "$temporary_binary" "$installed_binary"
    trap - EXIT

    printf 'Installed %s\n' "$installed_binary"
    case ":$PATH:" in
      *":$bin_dir:"*) ;;
      *) printf 'Add %s to PATH to run it by name.\n' "$bin_dir" ;;
    esac
    ;;
  remove|uninstall)
    if [[ -e "$installed_binary" || -L "$installed_binary" ]]; then
      rm -f -- "$installed_binary"
      printf 'Removed %s\n' "$installed_binary"
    else
      printf 'No installed binary at %s\n' "$installed_binary"
    fi
    ;;
  -h|--help|help)
    usage
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac
