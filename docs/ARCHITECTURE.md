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
| `config.rs` | Loads the folder scan override from the OS configuration directory. |
| `recent.rs` | Loads and saves recent file/folder paths in the OS configuration directory. |
| `theme.rs`, `icons.rs` | Styles, palettes, and inline SVG icons. |

## Event flow

`State::update` is the decision point for user actions and timer messages. Opening a file creates a `Document`, remembers its path, and switches mode. Opening a folder scans Markdown paths, then uses `folder.rs` to render and navigate them. Selecting a file opens a `Document` inside folder mode. `State::view` translates the current mode into widgets; it should not own navigation rules.

Subscriptions poll the selected document for changes every 600 ms and an open folder every 3 seconds. File dialogs run through `Task`s. The app also uses the OS to open links or another editor. Configuration and recent items are the only app-owned persistent files.

## Where to change behavior

- Markdown parsing or reload: `document.rs`; heading extraction: `outline.rs`.
- Folder discovery or ignored directories: `walk.rs` and `config.rs`.
- Folder ordering, search, or arrow selection: `folder.rs`, then check the `app.rs` call site.
- A new interaction: add a `Message` and handle it in `State::update`; keep views focused on presentation.
- Appearance: `theme.rs`, `icons.rs`, and [DESIGN.md](../DESIGN.md).

The useful seam is whether a rule can be exercised without creating an `iced` window. Keep such rules in the small modules and leave widget composition in `app.rs`.
