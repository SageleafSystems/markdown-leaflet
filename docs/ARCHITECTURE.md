# Architecture

Markdown Preview is one Rust desktop binary built with `iced`. Its main boundary is between filesystem/document rules and the UI event loop.

```text
path or file dialog ──→ folder scan ──→ folder browser ──→ selected path
                            │                                 │
                            └── config                         ▼
                                                       Document::open/reload
                                                         │           │
                                                         ▼           ▼
                                                   Markdown items   outline
                                                         └─────┬─────┘
                                                               ▼
                                                            iced view

click / key / timer ──→ Message ──→ State::update ──→ state or Task ──→ State::view
```

## Modules

| Module | Responsibility |
| --- | --- |
| `main.rs` | Declares modules and starts the app. |
| `app.rs` | Owns `State`, `Message`, subscriptions, tasks, and `iced` views. It coordinates other modules. |
| `document.rs` | Reads a Markdown file, parses render items, builds its outline, and reloads after a disk change. |
| `outline.rs` | Extracts headings and visual indices from parsed Markdown items. |
| `walk.rs` | Scans a folder for supported Markdown extensions. |
| `folder.rs` | Builds the folder tree, filters paths, expands selected ancestors, and chooses the next keyboard selection. |
| `config.rs` | Loads folder scan and theme settings, validates palette colors, and preserves TOML while saving appearance. |
| `native_menu.rs` | Bridges macOS menu bar events to `MenuAction`; other platforms use the in-window menu in `app.rs`. |
| `recent.rs` | Loads and saves recent file/folder paths in the OS configuration directory. |
| `theme.rs`, `icons.rs` | Styles, palettes, and inline SVG icons. |
| `resize.rs` | Gutter width anchors, drag deltas, snap selection, and preview width budget. |
| `press_area.rs` | Captures the exact pointer x on a divider press and forwards drawing to its child. |

## Event flow

`State::update` is the decision point for user actions and timer messages. Opening a file creates a `Document`, scans its parent folder, and enters folder mode with that file selected. Opening a folder scans Markdown paths, then uses `folder.rs` to render and navigate them. Selecting a file opens a `Document` inside folder mode. The left gutter shows Files; the right gutter has Outline and Details tabs. `State::view` translates the current mode into widgets; it should not own navigation rules.

Subscriptions poll the selected document for changes every 600 ms and an open folder every 3 seconds. File dialogs run through `Task`s. The app also uses the OS to open links or another editor. Configuration and recent items are the only app-owned persistent files.

The config file is loaded at startup. `Config::appearance` combines the chosen mode with built-in light/dark colors and optional palette overrides. View → Reload Theme re-reads only the theme into `State`; it leaves the current folder scan rules in place until restart. Menu actions become `Message::MenuAction` and transition in `State::update`. On macOS, `native_menu.rs` owns the platform menu and polls its event receiver; the rest of the app uses `iced` menus. About and shortcuts are in-app dialogs.

## Folder and gutter state

`Mode::Folder` also represents a file opened directly. Its root is the file's parent folder. `nav_cursor` drives the highlighted row independently of the selected `Document`, so arrow keys can highlight folders and move quickly through files without opening every intermediate file. A 160 ms delayed task opens the final file; its generation token discards superseded tasks. `open_file` includes the selected path even when the normal folder scan excludes it; `Message::FolderScanned` preserves that path while it exists. Keep these paths in sync when changing file discovery or recent-item restore.

`right_tab` chooses Outline or Details. The right toolbar button only reveals or hides that gutter; the tab buttons and Ctrl+Page Up/Down change `right_tab`. `sidebar_visible` and `inspector_visible` remember whether each gutter is open, and each gutter has an independently adjustable width. At widths below 1120 px, or when both adjusted gutters would leave less than 420 px for the preview, `active_gutter` decides which open gutter is shown; below 720 px, that gutter overlays the preview. The width budget includes each 10 px well and 20 px resize target; the adjacent edge cue is painted over the card's existing border and consumes no extra width. A toolbar toggle reflects the gutter that is actually shown at the current width. `hovered_resize` and `resize_drag` set the target for each transient resize cue; `resize_cues` holds animated opacity, and a 16ms subscription runs only during a 130ms transition. The line, boxed grip, and adjacent edge share this opacity, leaving the card's normal border intact. The drag records the exact pointer x and initial width on press; global movement applies a directional delta and clamps to the feasible preview width. Release snaps to a nearby eligible anchor, then clears the drag. Opening a folder or searching brings Files forward in the left gutter.

## Where to change behavior

- Markdown parsing or reload: `document.rs`; heading extraction: `outline.rs`.
- Folder discovery or ignored directories: `walk.rs` and `config.rs`.
- Folder ordering, search, or arrow selection: `folder.rs`, then check the `app.rs` call site.
- A new interaction: add a `Message` and handle it in `State::update`; keep views focused on presentation.
- Appearance: `theme.rs`, `icons.rs`, and [DESIGN.md](../DESIGN.md).

The useful seam is whether a rule can be exercised without creating an `iced` window. Keep such rules in the small modules and leave widget composition in `app.rs`.
