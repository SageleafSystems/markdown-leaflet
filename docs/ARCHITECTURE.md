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
| `app/` | The `iced` application. `state.rs` owns `State` (with `NavState`, `MenuState`, `FindState`); `message.rs` the `Message` enum; `update/` the transitions, one handler module per area (files, menu, navigation, keyboard, find, gutters, layout) routed from `update/mod.rs`; `subscription.rs` timers, key events, and window resizes; `view/` pure rendering (toolbar, menu, dialog, gutters, folder panes, panels, document). |
| `actions.rs` | `MenuAction`, shared by the in-window and native menus. |
| `domain/document.rs` | Reads a Markdown file, parses render items, builds its outline, reloads after a disk change, and formats inspector values. |
| `domain/outline.rs` | Extracts headings and visual indices from parsed Markdown items. |
| `domain/walk.rs` | Scans a folder for supported Markdown extensions using `ScanRules`; owns the default ignored directories. |
| `domain/folder.rs` | Builds the folder tree, filters paths, expands selected ancestors, and chooses the next keyboard selection. |
| `domain/workspace.rs` | Opens a file or folder into a `Workspace` (scan, selection restore, failures) and keeps a visible selection across rescans. |
| `domain/find.rs` | ASCII case-insensitive in-document search ranges. |
| `domain/editors.rs` | The editors offered by Open With. |
| `domain/recent.rs` | Loads and saves recent file/folder paths in the OS configuration directory. |
| `config/` | Loads user settings, parses palette overrides to plain RGB (`palette.rs`), supplies `ScanRules`, and preserves TOML while saving appearance. It does not import `iced` or `theme`. |
| `layout/` | Pure responsive rules with no `iced` dependency. `breakpoint.rs` holds every width threshold and the `Breakpoint`, `ToolbarDensity`, and `MenuLayout` enums; `budget.rs` the gutter width limits and preview budget; `plan.rs` `plan(Viewport, PanelIntent) -> LayoutPlan`, which says whether each gutter is `Hidden`, `Docked`, `Overlay`, or (Files only, in compact windows) a top `Strip` and at what width. Also owns `GutterSide`. |
| `gutter/` | `GutterState` (the user's visibility and active-side intent, tab, widths, drag, cue fades) with `RightTab` and `ResizeDrag` (`mod.rs`); width anchors, drag deltas, and snap selection (`resize.rs`). |
| `platform/` | OS integration: file pickers (`dialogs.rs`), the `Opener` trait for links and editors (`opener.rs`), and the macOS menu bar (`native_menu.rs`), which bridges events to `MenuAction`. Other platforms use the in-window menu in `app.rs`. |
| `ui/` | Rendering helpers with no application state: `theme.rs` (styles, palettes, `Appearance::from_config`), `icons.rs` (inline SVG), `press_area.rs` (captures the exact pointer x on a divider press), `find_viewer.rs` (markdown viewer that highlights find matches), and `locate_heading.rs` (scroll offset of a heading or match). |

Errors are typed per module (`DocumentError`, `ConfigError`, `OpenError`, `SelectionIssue`) with `thiserror`; `State` renders them into an error banner.

## Event flow

`State::update` is the decision point for user actions and timer messages. Opening a file or folder goes through `Workspace::open_file` or `Workspace::open_folder`, which scan Markdown paths and restore the selection; `State::show_workspace` applies the result. `domain/folder.rs` renders and navigates the tree. Selecting a file opens a `Document` inside folder mode. The left gutter shows Files; the right gutter has Outline and Details tabs. `State::view` translates the current mode into widgets; it should not own navigation rules.

Subscriptions poll the selected document for changes every 600 ms and an open folder every 3 seconds. File dialogs run through `Task`s. The app also uses the OS to open links or another editor. Configuration and recent items are the only app-owned persistent files.

The config file is loaded at startup. `Appearance::from_config` combines the chosen mode with built-in light/dark colors and optional palette overrides. View → Reload Theme re-reads only the theme into `State`; it leaves the current folder scan rules in place until restart. Menu actions become `Message::MenuAction` and transition in `State::update`. On macOS, `native_menu.rs` owns the platform menu and polls its event receiver; it installs the menu on the first poll tick, because winit replaces the main menu while launching; the rest of the app uses `iced` menus. About and shortcuts are in-app dialogs.

## Folder state

`Mode::Folder` also represents a file opened directly. Its root is the file's parent folder. `NavState::cursor` drives the highlighted row independently of the selected `Document`, so arrow keys can highlight folders and move quickly through files without opening every intermediate file. A 160 ms delayed task opens the final file; its generation token discards superseded tasks. `open_file` includes the selected path even when the normal folder scan excludes it; `Message::FolderScanned` preserves that path while it exists. Keep these paths in sync when changing file discovery or recent-item restore.

## Responsive layout

`State::viewport` holds the window width, plus one latch: once two gutters are allowed (from 1120px) they stay allowed down to `TWO_GUTTERS_HOLD` (32px) narrower, so a window edge hovering at the threshold does not flicker the second gutter; `Viewport::resized` applies it and the preview-width budget is still checked separately. A startup task reads it (`iced` reports no size until the first resize) and a `window::resize_events` subscription keeps it current through `Message::WindowResized`. Nothing stores derived layout: `State::layout_plan()` runs `layout::plan` on the viewport and `GutterState::intent()` whenever a view or handler needs it. Intent (what is open, which side is active, stored widths) lives in `GutterState` and survives resizes; the plan (what is shown, where, at what width) is recomputed. The toolbar, menus, panes, and the toggle and drag handlers all read the same plan, so no view compares a width itself; add or move a threshold only in `layout/breakpoint.rs`.

Below 720 px (`Compact`) Files becomes a mini-nav strip above the preview (`Placement::Strip`, built by `State::mini_nav`) and the right gutter overlays the preview, so both can be open together; from 720 px (`Medium`) at most one docks; from 1120 px (`Wide`) two dock if each stays within the 420 px preview minimum. The toolbar and Open Recent submenu switch shape at 900/560 and 490 px.

## Folder and gutter state

`GutterState::right_tab` chooses Outline or Details. The right toolbar button only reveals or hides that gutter; the tab buttons and Ctrl+Page Up/Down change it. `Message::TogglePanel` hides a gutter the plan shows and reveals one it does not. `sidebar_visible` and `inspector_visible` remember whether each gutter is open, and each gutter has an independently adjustable width. When both are open but only one fits, `GutterState::active` decides which is shown. A stored width shrinks at render time to keep the preview minimum and returns when the window widens. The width budget includes each 10 px well and 20 px resize target; the adjacent edge cue is painted over the card's existing border and consumes no extra width. A toolbar toggle and the View menu checkmarks reflect the gutter that is actually shown at the current width. `GutterState::hovered` and `drag` set the target for each transient resize cue, whose animated opacity `GutterState` holds, and a 16ms subscription runs only during a 130ms transition. The line, boxed grip, and adjacent edge share this opacity, leaving the card's normal border intact. The drag records the exact pointer x and initial width on press; global movement applies a directional delta and clamps to the feasible preview width. Release snaps to a nearby eligible anchor, then clears the drag. Opening a folder or searching brings Files forward in the left gutter.

## Where to change behavior

- Markdown parsing or reload: `domain/document.rs`; heading extraction: `domain/outline.rs`.
- Folder discovery or ignored directories: `domain/walk.rs` (`ScanRules`); `config/` supplies the user overrides.
- Folder ordering, search, or arrow selection: `domain/folder.rs`, then check the `app/view/folder_panes.rs` call site.
- A new interaction: add a `Message` in `app/message.rs` and handle it in the matching `app/update/` module; keep `app/view/` focused on presentation.
- Window-width behavior or a new breakpoint: `layout/breakpoint.rs` and `layout/plan.rs`, with a test; views take the `LayoutPlan`.
- Appearance: `ui/theme.rs`, `ui/icons.rs`, and [DESIGN.md](DESIGN.md).

The useful seam is whether a rule can be exercised without creating an `iced` window. Keep such rules in the small modules and leave widget composition in `app.rs`.
