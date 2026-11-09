# Markdown Preview

A native desktop viewer for reading Markdown files and browsing folders of Markdown. Open a file, follow its heading outline, or search a folder without moving into an editor.

The first release is planned as a **source build for Linux and macOS**. There are no downloadable binaries yet. Windows has not been verified. The project is preparing for a public GitHub release; licensing is being decided before publication.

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

For a standalone executable, run `cargo build --release --locked`; the binary is `target/release/markdown-preview-rust`. Linux builds need the native libraries used by `iced` and the file dialogs; the CI workflow is the reference for Ubuntu packages. The macOS CI job checks that the source builds there.

## Use

| Action | Shortcut |
| --- | --- |
| Open file | Ctrl/⌘ O |
| Open folder | Ctrl/⌘ Shift O |
| Close current | Ctrl/⌘ W |
| Focus folder search | Ctrl/⌘ F |
| Move through visible files | ↑ / ↓ |
| Quit | Ctrl/⌘ Q |

Folders start collapsed. Search matches filenames or relative paths. Selecting a search result expands its ancestor folders. Open documents are checked for edits about every 600 ms, and open folders are rescanned about every 3 seconds. Recent paths are stored locally in the OS configuration directory.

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

Every color is optional and accepts `#RRGGBB`. Available roles are `background`, `surface`, `surface_alt`, `border`, `text`, `text_muted`, `accent`, `on_accent`, `danger`, `warning`, `resize`, `file_icon`, `folder_icon`, and `utility_icon`. Missing roles use the built-in palette. The app loads the file at startup; **View → Reload Theme** applies theme edits while it runs. The `include` scan rules continue to apply from startup. The Appearance menu writes the selected mode back to the file while preserving comments and other settings. Invalid theme values show an error and leave the last valid appearance active. See [src/config.rs](src/config.rs) for the default ignored directories.

The app menu includes About and Quit; File has open, recent, and close actions; View has panel and appearance controls; Help lists shortcuts. macOS uses the native menu bar, while other platforms show these menus in the window.

## Project status

CI is configured to check formatting, Clippy, tests, and source builds on Linux and macOS; it has not run on GitHub yet. Visual flows still need a real display check before the first release. The app reads local Markdown files and opens links through the OS; it does not edit documents. Folder search currently scans the in-memory file list for each query, which may slow down in very large trees.

See [ROADMAP.md](ROADMAP.md) for planned validation and improvements. [Architecture](docs/ARCHITECTURE.md) explains the code. [Desktop release check](docs/MANUAL_TEST.md) lists the display checks still needed. [Contributing](CONTRIBUTING.md) has the development workflow. Security reports should follow [SECURITY.md](SECURITY.md).
