# Markdown Leaflet

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/markdown-leaflet-logo-dark.svg">
    <img src="assets/brand/markdown-leaflet-logo.svg" alt="Markdown Leaflet logo" width="640">
  </picture>
</p>

<p align="center">
  <img src="docs/screenshots/theme-light.png" alt="Markdown Leaflet light theme" width="49%">
  <img src="docs/screenshots/theme-dark.png" alt="Markdown Leaflet dark theme" width="49%">
</p>

[![CI](https://github.com/SageleafSystems/markdown-leaflet/actions/workflows/ci.yml/badge.svg)](https://github.com/SageleafSystems/markdown-leaflet/actions/workflows/ci.yml)
[![License: GPL v3 or later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Platforms: Linux | macOS | Windows](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey.svg)
![Rust: 1.93+](https://img.shields.io/badge/rust-1.93%2B-orange.svg)

A native desktop viewer for reading Markdown files and browsing folders of Markdown. Open a file, follow its heading outline, or search a folder without moving into an editor.

The app builds on Linux, macOS, and Windows. Windows CI checks the command-line launch; the graphical interface still needs manual verification. This is an early alpha: expect rough edges.

This application is inspired by the most excellent Markdown Preview for MacOS https://github.com/pluk-inc/markdown-preview.

## Quick start

Install a current Rust toolchain with Cargo, then run:

```sh
cargo run --locked
cargo run --locked -- path/to/notes
```

See [Installing](docs/INSTALLING.md) for command-line options, the `install.sh` launcher, and macOS, Linux, and Windows downloads.

## Features

- Open a Markdown file or browse a whole folder of them, with live reload as files change.
- A heading outline and a Details panel for quick navigation.
- Full-text folder search, find-in-document, and selectable/copyable rendered text.
- One light and one dark theme, with colors and accent gradients configurable in `config.toml`.
- A lightweight edit mode for `.md`/`.txt` files alongside the read-only preview.

## Use cases

- **Reading project docs without leaving your terminal flow.** Point it at a repo's `docs/` folder and browse READMEs, ADRs, or specs with outline navigation and full-text search, instead of opening each file in an editor tab.
- **Browsing a personal notes vault.** Open a folder of linked Markdown notes (Obsidian-style or plain) and navigate by heading outline and folder search, with live reload as notes change.
- **Quick-reading a cloned repo or downloaded changelog.** Open a single `.md` file fast, without spinning up a full IDE, to check a README or CHANGELOG before deciding whether to dig in.
- **Reviewing and lightly editing notes in place.** Use the built-in edit mode for small fixes to `.md`/`.txt` files without switching tools.

## Documentation

- [Usage](docs/USAGE.md) — keyboard shortcuts, text selection, and other behavior.
- [Configuration](docs/CONFIGURATION.md) — `config.toml`, themes, and folder scan rules.
- [Architecture](docs/ARCHITECTURE.md) — how the code is put together.
- [Contributing](CONTRIBUTING.md) — development workflow, checks, and how tasks are tracked (Backlog.md).
- [Security](SECURITY.md) — how to report a vulnerability.

## Project status

- CI checks formatting, Clippy, tests, and source builds on Linux and macOS.
- The app reads local Markdown files and opens links through the OS; it does not edit documents.
- Folder search scans the in-memory file list per query, which may slow down in very large trees.

The [logo and app icon](assets/brand/README.md) are available as SVG and PNG, with editable VectorCraft source files.

## License

Copyright (C) 2026 Sageleaf Systems. Licensed under the [GNU General Public License v3.0 or later](LICENSE) (`GPL-3.0-or-later`).
