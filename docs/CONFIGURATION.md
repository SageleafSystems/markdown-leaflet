# Configuration and themes

The app skips common dependency, cache, and build folders such as `.git`, `node_modules`, and `target`. To include one of these, or to exclude extra files or folders of your own (for example `.claude`), put this in the platform configuration directory at `markdown-leaflet/config.toml`:

```toml
include = ["node_modules"]
exclude = [".claude", "drafts"]
```

The same file controls appearance and semantic colors:

```toml
[theme]
appearance = "system" # system, light, or dark

[theme.light]
accent = "#2F9E58"

[theme.dark]
accent = "#A6FF00"
```

Older appearance names in saved config files map to Light or Dark; use `[theme.light]` and `[theme.dark]` for palette overrides.

The left and right gutter cards share an accent gradient you can adjust under `[theme.gradient]`, then apply with **View → Reload Theme**:

```toml
[theme.gradient]
style = "border" # "border" (default) fades the card's border; "fill" fades its fill instead
angle = 45       # degrees of tilt from straight down
opacity = 0.35   # how far the gradient leans toward the accent, 0 to 1
```

Gutter cards no longer cast an accent glow. An existing `glow` value is accepted for compatibility but has no visual effect. In dark mode, the card border stays dark regardless of `opacity`; the light-mode border still responds to it.

Colors are optional and accept `#RRGGBB`; missing roles fall back to the built-in palette. Available roles: `background`, `surface`, `surface_alt`, `border`, `text`, `text_muted`, `accent`, `on_accent`, `danger`, `warning`, `resize`, `file_icon`, `folder_icon`, `utility_icon`.

The app loads `config.toml` at startup. **View → Reload Theme** re-reads it without restarting; the `include` scan rules still apply from startup only. Invalid theme values show an error and keep the last valid appearance active. See [src/domain/walk.rs](../src/domain/walk.rs) for the default ignored directories.

Other `config.toml` settings:

| Table | Key | Values | Default | Effect |
| --- | --- | --- | --- | --- |
| `[preview]` | `font` | `system`, `sans`, `serif`, `mono` | `system` | Body font of rendered Markdown. Non-system fonts are bundled (Source Sans 3, Source Serif 4, Source Code Pro; SIL OFL, see `assets/fonts/`), so they render identically on every OS; code blocks always stay monospace. Also settable from View → Preview Font. |
| `[links]` | `external_markdown` | `ask`, `folder`, `document` | `ask` | What happens when you follow a link to a Markdown file outside the open folder: ask via dialog, open that file's folder, or open just the file. Tick "Always do this" in the dialog to set it; View → Ask About External Links resets to `ask`. |
| `[files]` | `show_text` | `true`, `false` | `false` | List `.txt` files (opened as monospace text). Also toggled via **Show Text Files (.txt)** in any Files-list right-click menu. |
| `[animation]` | `enabled` | `true`, `false` | `true` | `false` makes gutters open/close instantly instead of sliding. |
| `[logging]` | `verbosity` | `terse`, `verbose` | `terse` | How much detail text-format log lines show; `--log-verbosity` on the command line overrides this. |

The View → Appearance menu writes the selected mode back to `config.toml`, preserving comments and other settings.
