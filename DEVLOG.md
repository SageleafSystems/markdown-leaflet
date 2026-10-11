# Devlog

Running notes on things that work but may need refactoring or reworking
later. Not a changelog — see `git log` for that.

## 2026-10-11 — initial v1 skeleton + outline/search + ignore config

- **`src/main.rs` is doing too much.** Config, outline extraction, the
  folder walk, the iced `State`/`Message`/view, and the file dialogs are
  all in one file. Fine at ~350 lines; split into modules (`config`,
  `outline`, `walk`, `app`) once it crosses ~500-600 or before adding
  another mode.
- **Outline jump is approximate, not exact.** `extract_outline` computes
  each heading's position as `byte_offset / total_bytes` and jumps via
  `snap_to` + `RelativeOffset`. That's a fraction of the *scrollable's*
  range, not the document's — it'll drift on documents with very uneven
  heading density (e.g. a huge code block between two headings) or once
  there's chrome above/below the scroll area that changes its effective
  range. iced 0.14 has no scroll-to-widget primitive; getting pixel-exact
  jumps would mean tracking real widget layout some other way (possibly
  a custom widget, or waiting on an iced API addition). Revisit before
  calling the outline feature "done."
- **Outline/file-list rows are plain `button` widgets.** Works, but a
  real list/tree widget would handle keyboard nav, selection highlighting,
  and eventually a nested folder tree (currently flat) more cleanly.
  Worth it once the flat file list starts feeling wrong on real folders.
- **Fuzzy search rescans and rescales on every keystroke.** Fine at
  dozens-to-low-hundreds of files; untested at real scale. If folders
  with thousands of markdown files turn out to be a real case, cache the
  match scores and only recompute the delta, or move matching off the
  UI thread.
- **Document re-parses from scratch on every open/select**, including
  re-reading the file from disk. No cache of already-opened docs when
  flipping between files in a folder — switching back to a previously
  viewed file reparses it instead of reusing the `Document`. Simple fix
  later: keep a small LRU of parsed `Document`s per folder session.
- **Single global `error: Option<String>`** on `State` gets overwritten
  by whatever failed last, with no indication of *which* operation it
  came from. Fine for a v1 with one thing happening at a time; will need
  real per-context error handling once there's async work that can race
  (e.g. a folder scan plus a file pick in flight together).
- **CLI arg parsing is a single positional `std::env::args().nth(1)`.**
  Deliberately minimal for v1 (no edit mode, no CLI/URL-scheme per the
  opportunity doc), but it's the seam where `mdp`-style CLI invocation
  would plug in later — swap to `clap` then, not before.
- **Ignore-list config** (`~/.config/markdown-preview-rust/config.toml`,
  `include = [...]` to un-ignore a default) is deliberately one-directional
  — no `exclude` list for extra custom ignores yet. Add one if it turns
  out people want to exclude project-specific junk dirs beyond the
  defaults (e.g. a generated-docs output folder).
- **No integration/UI tests**, only two unit tests on the ignore-list
  logic. Everything else has been smoke-tested by running the binary
  headless-but-not-crashing — real verification of rendering/layout still
  needs eyes on a display.

## 2026-10-11 — native macOS toolbar restyle, light/dark mode, inspector, Open With

- **Light/dark is detected once at launch (`dark_light::detect()`), not
  watched live.** `app::detect_appearance` runs at `State::new` and falls
  back to the dark palette if the platform can't say (headless Linux/CI
  included, which is what this dev box actually is). Switching the OS
  appearance while the app is running won't repaint it. `dark-light` does
  expose a `subscribe()`/`stream()` watcher that could feed an iced
  `Subscription` for that; revisit if live-follow turns out to matter more
  than restart-to-pick-up-the-new-mode.
- **Icons are now hand-authored inline SVG (`src/icons.rs`), not emoji.**
  Each is a tiny `<svg>` fragment rendered through iced's `svg` widget
  (newly enabled `iced` feature) and tinted per-call via `svg::Style::color`,
  so one handle serves both palettes. Picked over an icon font/sprite sheet
  to avoid a new asset pipeline for ~7 glyphs.
- **"Open With" is a real `pick_list` against a fixed, hand-picked editor
  list** (`app::EDITORS`), not a scan of installed apps — there's no
  reliable cross-platform way to enumerate "apps that declare an editor
  role for Markdown" the way the reference macOS app does. Picking an
  entry shells out via `open::with`; if that editor isn't actually
  installed, the attempt just surfaces `open`'s error in the banner.
  The picker always shows the "Open With" placeholder rather than
  remembering the last choice, since there's no single "current editor"
  concept to reflect back.
- **Inspector panel is new** (`app::inspector_panel`): name, location,
  size, time-since-modified, heading count, word count. Size/mtime are
  captured on `Document::open`/`reload_if_changed` rather than `stat`-ing
  the file again on every frame.
- **Share copies raw Markdown source to the clipboard** via
  `iced::clipboard::write`, reusing the `Document::raw` field that's now
  kept alongside the parsed `markdown::Item`s (previously only the parsed
  form was retained).
- **No custom-drawn traffic lights / unified title bar.** The screenshot
  this restyle was matched against is a real macOS app, so its traffic
  lights are OS chrome, not something it draws — faking that on a
  cross-platform iced app (especially on Linux, where this is actually
  built and run) would be inauthentic. The in-app toolbar strip
  (sidebar toggle, title, Open With, inspector, share, search) sits below
  whatever title bar the OS actually gives the window.
- **Not visually verified on a real display.** This dev environment has no
  screenshot tool wired up (no `grim`/`gnome-screenshot`/etc. despite a
  Wayland session), so this pass was checked by clean `cargo build`/
  `cargo clippy` plus a few-second unattended run against `DEVLOG.md`
  (no panic). Actually eyeballing contrast, spacing, and the Open With
  menu's placement against the reference screenshot is still open.

## 2026-10-11 — live reload, module split, Ctrl+Q, dark/green theme

- **Live reload is poll-based, not inotify-based.** `Document::reload_if_changed`
  (`src/document.rs`) is driven by a 600ms `iced::time::every` subscription
  rather than a filesystem watcher (`notify` crate). Simpler, no new
  dependency, and fine at this scale; revisit if the poll interval ever
  needs to be faster than feels free, or if watching a whole folder's
  worth of files (not just the one currently open) becomes a goal.
- **`src/main.rs` split into `config`/`outline`/`walk`/`document`/`app`/`theme`**
  per last devlog's note that it should happen before ~500-600 lines.
  `main.rs` is now just `mod` declarations + `app::run()`.
- **Two "passing" tests in `walk.rs` were actually dead** — they pointed at
  `/tmp/ignoretest`, a fixture that was never created anywhere, so they
  failed on any fresh checkout. Fixed by having each test build its own
  temp fixture.
- **Visual theme (`src/theme.rs`) is intentionally not a literal Finder
  clone.** Scope was agreed as "aesthetic + simple icons": the dark/green
  palette, rounded panels, and a breadcrumb+search toolbar, using plain
  Unicode glyphs (📄 🔍 ▸) rather than an icon font/SVG set. No
  Favorites/Tags/iCloud-style sidebar (nothing in this app maps to those
  categories) and no custom scrollbar styling. Revisit if a closer visual
  match is wanted later.
- **Keyboard subscription (`iced::keyboard::listen()`) currently only
  handles Ctrl+Q.** Every keyboard event (including key-up and modifier
  changes) round-trips through `Message::KeyPressed` even though only one
  combination does anything — fine at this scale, but if more shortcuts
  get added, worth filtering to just `KeyPressed` events before mapping
  instead of matching inside `update`.
