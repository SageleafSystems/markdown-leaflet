# Markdown Preview

<img src="assets/brand/markdown-preview-logo.svg" alt="Markdown Preview logo" width="640">

A native desktop viewer for reading Markdown files and browsing folders of Markdown. Open a file, follow its heading outline, or search a folder without moving into an editor.

The app can be built from source on Linux and macOS. There are no downloadable binaries yet, and Windows has not been verified. The project is preparing for a public GitHub release.

This application is inspired by the most excellent Markdown Preview for MacOS https://github.com/pluk-inc/markdown-preview.

## Build and run

Install a current Rust toolchain with Cargo, then run:

```sh
cargo run --locked
```

Pass a Markdown file or folder to open it at launch:

```sh
cargo run --locked -- path/to/notes
cargo run --locked -- path/to/notes/readme.md
```

To install a user-local executable in `~/.local/bin`, run:

```sh
./scripts/install.sh
```

The script builds a release binary and replaces any previous copy installed at that location. Run `./scripts/install.sh remove` to remove it; `uninstall` is also accepted. Use `PREFIX=/some/path ./scripts/install.sh` to choose another prefix (the binary goes in its `bin/` subdirectory); use the same `PREFIX` when removing it. Ensure the chosen `bin/` directory is on your `PATH` to launch `markdown-preview-rust` by name.

To build without installing, run `cargo build --release --locked`; the binary is `target/release/markdown-preview-rust`. Linux builds need the native libraries used by `iced` and the file dialogs; the CI workflow is the reference for Ubuntu packages. The macOS CI job checks that the source builds there.

## Use

| Action                     | Shortcut                  |
| -------------------------- | ------------------------- |
| Open file                  | Ctrl/⌘ O                  |
| Open folder                | Ctrl/⌘ Shift O            |
| Close current              | Ctrl/⌘ W                  |
| Find in document           | Ctrl/⌘ F                  |
| Next / previous match      | Ctrl/⌘ G / Ctrl/⌘ Shift G |
| Focus folder search        | Ctrl/⌘ Shift F            |
| Move through visible files | ↑ / ↓                     |
| Select all preview text    | Ctrl/⌘ A                  |
| Copy selected text         | Ctrl/⌘ C or Ctrl Insert   |
| Find the selected text     | Ctrl/⌘ E                  |
| Quit                       | Ctrl/⌘ Q                  |

Drag across the preview to select text, shift+click to extend a selection, double-click for a word, and triple-click for a paragraph. Right-click the preview for copy, select, find, and link actions. On Linux a selection also fills the primary selection, so middle-click pastes it elsewhere.

Folders start collapsed. Folder search matches filenames or relative paths. Selecting a search result expands its ancestor folders. Document Find highlights matches in rendered text and wraps when moving between results; Escape closes its bar. Open documents are checked for edits about every 600 ms, and open folders are rescanned about every 3 seconds. Recent paths are stored locally in the OS configuration directory.

### Configuration and themes

The app skips common dependency, cache, and build folders such as `.git`, `node_modules`, and `target`. To include one of these, put this in the platform configuration directory at `markdown-preview-rust/config.toml`:

```toml
include = ["node_modules"]
```

The same file controls appearance and semantic colors:

```toml
[theme]
appearance = "system" # system, light, or dark

[theme.dark]
accent = "#30D158"
file_icon = "#81B8EB"
folder_icon = "#EDBB67"
utility_icon = "#9FC4AE"

[theme.light]
accent = "#1AB04E"
```

Every color is optional and accepts `#RRGGBB`. Available roles are `background`, `surface`, `surface_alt`, `border`, `text`, `text_muted`, `accent`, `on_accent`, `danger`, `warning`, `resize`, `file_icon`, `folder_icon`, and `utility_icon`. Missing roles use the built-in palette. The app loads the file at startup; **View → Reload Theme** applies theme edits while it runs. The `include` scan rules continue to apply from startup. The Appearance menu writes the selected mode back to the file while preserving comments and other settings. Invalid theme values show an error and leave the last valid appearance active. See [src/domain/walk.rs](src/domain/walk.rs) for the default ignored directories.

The app menu includes About and Quit; File has open, recent, and close actions; View has panel and appearance controls; Help lists shortcuts. macOS uses the native menu bar, while other platforms show these menus in the window.

## Project status

CI is configured to check formatting, Clippy, tests, and source builds on Linux and macOS; it has not run on GitHub yet. Visual flows still need a real display check before the first release. The app reads local Markdown files and opens links through the OS; it does not edit documents. Folder search currently scans the in-memory file list for each query, which may slow down in very large trees.

See [ROADMAP.md](docs/ROADMAP.md) for planned validation and improvements. [Architecture](docs/ARCHITECTURE.md) explains the code. [Desktop release check](docs/MANUAL_TEST.md) lists the display checks still needed. [Contributing](CONTRIBUTING.md) has the development workflow. Security reports should follow [SECURITY.md](SECURITY.md).

The [logo and app icon](assets/brand/README.md) are available as SVG and PNG, with editable VectorCraft source files.

## License

Copyright (C) 2026 Sageleaf Systems. Licensed under the [GNU General Public License v3.0 or later](LICENSE) (`GPL-3.0-or-later`).
