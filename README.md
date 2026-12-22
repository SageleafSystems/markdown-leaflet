# Markdown Leaflet

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/markdown-leaflet-logo-dark.svg">
    <img src="assets/brand/markdown-leaflet-logo.svg" alt="Markdown Leaflet logo" width="640">
  </picture>
</p>

<p align="center">
  <img src="assets/screenshots/theme-light.png" alt="Markdown Leaflet light theme" width="49%">
  <img src="assets/screenshots/theme-dark.png" alt="Markdown Leaflet dark theme" width="49%">
</p>

[![CI](https://github.com/SageleafSystems/markdown-leaflet/actions/workflows/ci.yml/badge.svg)](https://github.com/SageleafSystems/markdown-leaflet/actions/workflows/ci.yml)
[![License: GPL v3 or later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Platforms: Linux | macOS | Windows](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey.svg)
![Rust: 1.93+](https://img.shields.io/badge/rust-1.93%2B-orange.svg)

A native desktop viewer for reading Markdown files and browsing folders of Markdown. Open a file, follow its heading outline, or search a folder without moving into an editor.

The app builds on Linux, macOS, and Windows. Windows CI checks the command-line launch; the graphical interface still needs manual verification. This is an early alpha: expect rough edges.

This application is inspired by the most excellent Markdown Preview for MacOS https://github.com/pluk-inc/markdown-preview.

## Build and install from source

Install Git and [Rust with rustup](https://rust-lang.org/tools/install/). This project requires Rust 1.93 or newer. Clone the repository and run the commands for your OS from the checkout.

```sh
git clone https://github.com/SageleafSystems/markdown-leaflet.git
cd markdown-leaflet
```

### macOS

If you don't already have Xcode or its Command Line Tools, install the tools with `xcode-select --install` and finish the setup in the system dialog. [Apple's installation guide](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools)

```sh
./scripts/bundle-macos.sh
```

The script builds and signs `target/macos/Markdown Leaflet.app` for your Mac. Open that folder in Finder, drag the app into Applications, and launch it from there. To install a terminal launcher instead, run `./scripts/install.sh` and make sure `~/.local/bin` is on your `PATH`.

### Linux

On Debian or Ubuntu, install the compiler and native libraries before building. On other distributions, install the equivalent development packages.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libasound2-dev libudev-dev \
  libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev \
  libxrandr-dev libxinerama-dev libgl1-mesa-dev libdbus-1-dev
./scripts/install.sh
```

The script builds a release binary and installs it in `~/.local/bin` along with a desktop launcher and icons. Make sure `~/.local/bin` is on your `PATH`, then launch Markdown Leaflet from your application menu or run `markdown-leaflet` in a terminal.

### Windows

Use the MSVC Rust toolchain. If you need Visual Studio Build Tools, select **Desktop development with C++** and include a Windows SDK. [Microsoft's Rust setup guide](https://learn.microsoft.com/en-us/windows/dev-environment/rust/setup)

Open a new PowerShell window after installing Rust. From the checkout, build and install the executable for your user account.

```powershell
cargo install --path . --locked
markdown-leaflet.exe --version
```

Cargo installs the executable in `%USERPROFILE%\.cargo\bin` by default. Run `markdown-leaflet.exe` to launch the app. [Cargo install reference](https://doc.rust-lang.org/cargo/commands/cargo-install.html)

### Build without installing

Run `cargo build --release --locked` from the checkout. The executable is `target/release/markdown-leaflet` on macOS and Linux, and `target\release\markdown-leaflet.exe` on Windows. To build and open a file or folder in one step, run `cargo run --locked -- path/to/notes`.

See [Installing](docs/man/INSTALLING.md) for command-line options, uninstall instructions for the launcher script, and release packages.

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

- [Usage](docs/man/USAGE.md) — keyboard shortcuts, text selection, and other behavior.
- [Interface canon](docs/canon/README.md) — product interface rules; the longer [design draft](docs/drafts/DESIGN.md) remains under review.
- [Architecture](docs/arch/ARCHITECTURE.md) — how the code is put together.
- [Contributing](CONTRIBUTING.md) — development workflow, checks, and how tasks are tracked (Backlog.md).
- [Security](SECURITY.md) — how to report a vulnerability.

## Project status

- CI checks formatting, Clippy, tests, and source builds on Linux and macOS.
- The app reads local Markdown files, opens links through the OS, and supports lightweight editing of `.md` and `.txt` files.
- Folder search scans the in-memory file list per query, which may slow down in very large trees.

The [logo and app icon](assets/brand/README.md) are available as SVG and PNG, with editable VectorCraft source files.

## License

Copyright (C) 2026 Sageleaf Systems. Licensed under the [GNU General Public License v3.0 or later](LICENSE) (`GPL-3.0-or-later`).
