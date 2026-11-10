# Architecture and open-source readiness plan

Status: proposed. Source: architecture audit of `main` at `60331eb`.

## Goals

- Layer the code so each module has one reason to change and depends only downward.
- Keep rules that can run without an `iced` window out of the UI layer.
- Make the repository ready to publish under **GPL-3.0-or-later**, copyright Sageleaf Systems.

## Non-goals

- No behavior or visual changes. Every phase must leave the app behaving as before.
- No rewrite of markdown parsing away from `iced::widget::markdown`. The coupling is accepted and documented (task 2.4).

## Ground rules

- Every task is one commit that passes `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`.
- Tasks that move code must not change it in the same commit. Move first, then refactor.
- Tasks that touch visible behavior record the OS and manual steps from `docs/MANUAL_TEST.md`.
- Phases run in order. Tasks inside a phase can be reordered unless a dependency is noted.

## Target layout

```text
src/
  main.rs                  wiring only
  app/
    mod.rs                 run()
    state.rs               State, Mode
    message.rs             Message, MenuAction
    subscription.rs
    update/                mod.rs dispatch; navigation, find, gutters, menu, document
    view/                  mod.rs; toolbar, menu, dialog, gutters, folder_panes, document
  domain/                  no iced dependency except markdown item types (named `domain`, not `core`, to avoid shadowing the `core` crate)
    document.rs  outline.rs  folder.rs  walk.rs  find.rs  recent.rs  workspace.rs  editors.rs
  config/                  mod.rs (load/save), palette.rs (overrides, validation)
  gutter/                  resize.rs, ResizeDrag, ResizeCue (state plus pure math)
  ui/                      theme.rs, icons.rs, press_area.rs, locate_heading.rs, find_viewer.rs
  platform/                native_menu.rs (macOS), opener.rs
```

Dependency direction: `app` → `gutter`, `ui`, `domain`, `config`, `platform`. `ui` and `domain` never import `app`. `config` imports neither `ui` nor `iced`.

## Phase 0: Licensing and repository hygiene

Blocks publication. Low risk, no code changes.

- [x] **0.1 Add `LICENSE`.** Use the verbatim GPL-3.0 text. Decision recorded: **GPL-3.0-or-later**, chosen over GPL-2.0-only for Apache-2.0 compatibility with the dependency tree and GPLv3/AGPL interop. Copyright holder: Sageleaf Systems. Add a `Copyright (C) <year> Sageleaf Systems` notice to the README.
- [x] **0.2 Add SPDX headers.** `// SPDX-License-Identifier: GPL-3.0-or-later` as the first line of each `.rs` file and script.
- [x] **0.3 Dependency license audit.** GPLv3 accepts MIT, BSD, ISC, Zlib, Unlicense, and Apache-2.0, but not GPL-2.0-only-only or proprietary code. Add `deny.toml` (`cargo-deny`) with that allowlist. Run `cargo deny check licenses` and resolve any incompatible crates before release. Also confirm the license of the hand-drawn icons and fonts, if any ship.
- [x] **0.3a Confirm copyright ownership.** Get written confirmation that all contributors to the private history assigned or licensed their work to Sageleaf Systems.
- [x] **0.3b Decide CLA versus DCO (decided: DCO).** A DCO keeps contributors' copyright and cannot support proprietary relicensing later. A CLA granting Sageleaf the right to relicense is needed if a commercial dual license is possible. Decide before accepting any outside contribution. Default if undecided: DCO.
- [x] **0.4 Cargo metadata.** Add `license = "GPL-3.0-or-later"`, `repository`, `readme`, `rust-version`, `keywords`, `categories`. Keep `publish = false` until a crates.io decision is made.
- [x] **0.5 Update docs for the license.** README license section, CONTRIBUTING (contributions are licensed GPL-3.0-or-later; apply the 0.3b outcome: DCO `Signed-off-by` or CLA), and the `OPEN_SOURCE_PLAN.md` "License selection is deferred" line (now decided).
- [x] **0.6 Remove stray assets.** Delete `ui/moods/image-0001 2.png` (duplicate, space in name). Decide whether `ui/moods/` ships: remove it, or move it to `docs/design/` with provenance noted.
- [x] **0.7 Tidy root docs.** Keep README, LICENSE, CONTRIBUTING, SECURITY, AGENTS, CHANGELOG at the root. Move `DESIGN.md`, `ROADMAP.md` into `docs/`, and `OPEN_SOURCE_PLAN.md` into `docs/internal/` (also removed the unreferenced `ui/moods/` image). Fix inbound links and the `AGENTS.md` pointers, and update `scripts/build-public-snapshot.sh` allowlist paths.
- [x] **0.8 Tooling config.** Add `rust-toolchain.toml` (or document the MSRV), a `[lints]` table in `Cargo.toml` (move `-D warnings` policy out of CI flags where practical), `.editorconfig`, `dependabot.yml`.
- [x] **0.9 CI hardening.** Pin actions by SHA, add `Swatinem/rust-cache`, add a `cargo deny check` job, and add `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings`.

Done when: a clean checkout has a license, passes `cargo deny check`, and the public snapshot script includes the new files.

## Phase 1: Break dependency cycles

Small, mechanical, and a prerequisite for the split in Phase 3.

- [x] **1.1 Move `MenuAction` out of `app.rs`** into a shared module (`app/message.rs` once it exists; a temporary `src/actions.rs` before). `native_menu.rs` must no longer import `crate::app`.
- [x] **1.2 Introduce `ScanRules`.** `walk::collect_markdown_files` takes `&ScanRules` (ignored directory names, extensions) instead of `&Config`. `Config` exposes `scan_rules()`. Existing `walk` tests keep passing.
- [x] **1.3 Decouple `config` from `theme`.** Palette overrides parse to plain RGB values in `config/palette.rs`. The conversion to `iced::Color` and `Appearance` moves to `ui/theme.rs` (`Appearance::from_config`). `config` no longer imports `iced` or `theme`. Depends on: nothing; unblocks 2.1.
- [x] **1.4 Make `resize` own its drag types.** Move `ResizeDrag`, `ResizeCue`, `ResizeTransition`, and `GutterSide` out of `app.rs` into `gutter/`. Pure code stays testable.

Done when: `grep -R "crate::app" src --include=*.rs` returns only files under `app/`, and `config` has no `iced` import.

## Phase 2: Extract domain logic from `app.rs`

Each task adds unit tests for logic that is currently only reachable through `State`.

- [x] **2.1 `domain/find.rs`.** Move `find_ascii_case_insensitive` and match counting out of `app.rs`, with the two existing `find_tests`. `FindViewer` stays in `ui/` and calls into `domain::find`.
- [x] **2.2 `domain/workspace.rs`.** Extract the file-system and scan decisions from `open_file`, `open_folder`, and `show_folder` into `Workspace::open_file(path, &ScanRules)` and `Workspace::open_folder(path, selected, &ScanRules)`, returning a result struct (root, files, selected document, restore warning). `State` only applies the result. Tests: file outside the scan rules is still included, missing folder, vanished selected file.
- [x] **2.3 `domain/editors.rs` and `platform/opener.rs`.** Move the `EDITORS` table and `compact_recent_label` into `domain`. Put `open::that` and `open::with` behind a small `Opener` trait in `platform/opener.rs` so `update` does not call the OS directly and tests can substitute a fake.
- [x] **2.4 Typed errors.** Replace `Result<_, String>` in `Config`, `Document`, `recent`, and `Workspace` with per-module error enums (`thiserror`). `ErrorNotice` takes any `Display` error. (Decided against a separate `Retry` enum: the notice keeps the `Message` to replay, which is the Elm-style retry.) Document in `ARCHITECTURE.md` that `domain::document` and `domain::outline` use `iced::widget::markdown` types by decision.
- [x] **2.5 Move `human_size` and `row_label` helpers** next to the inspector view or into `domain::format`, whichever the Phase 3 split leaves them closest to.

Done when: `app.rs` no longer contains filesystem calls, `std::fs`, or `open::`.

## Phase 3: Split `app.rs`

Pure moves first. Do not combine with logic changes.

- [x] **3.1 Create `app/` and move `run`, `State`, `Mode`, `Message`, `Dialog`, `AppMenu`** into `mod.rs`, `state.rs`, `message.rs` with no other change.
- [x] **3.2 Extract `view/`.** One commit per file: `toolbar`, `menu` (`menu_bar`, `menu_popup`, `menu_row*`), `dialog`, `gutters` (`sidebar_well`, drag handles, `gutter_card`, `card_with_resize_edge`, `gutter_tabs`), `folder_panes` (`file_list`, `folder_panes`, `search_bar`), `document` (`render_markdown`). Views become free functions taking `&State` (or the narrow sub-state they need).
- [x] **3.3 Extract `ui/` widgets.** `LocateHeading` to `ui/locate_heading.rs`; `FindViewer` to `ui/find_viewer.rs`; move `theme.rs`, `icons.rs`, `press_area.rs` into `ui/`.
- [x] **3.4 Split `update` by message group** into `app/update/{navigation,find,gutters,menu,document}.rs`. `update/mod.rs` only matches on `Message` and delegates. Move `subscription` into `app/subscription.rs`.
- [x] **3.5 Group `State` into sub-states.** `GutterState`, `NavState`, `FindState`, and `MenuState`, each owning its transitions. Apply the `cfg(target_os = "macos")` split once in `MenuState` or behind `platform::MenuHost` (native and in-window implementations) so `update` and `view` are free of `cfg`.
- [x] **3.6 Move folder-tree row building** (`folder_tree_rows`, `folder_file_row`) so rule decisions live in `domain::folder` and only widget construction stays in `view/folder_panes.rs`.

Done when: no file in `src/` exceeds roughly 600 lines, and `view/` code has no `&mut self` or `Task`. (Met; the largest file is `ui/theme.rs` at 584 lines.)

## Phase 4: Tests and documentation

- [ ] **4.1 State-transition tests.** Drive `update` with `Message` values and assert state with no window: nav debounce generation discard, gutter width budget at 720 and 1120 px, folder scan preserving the selected path, theme reload.
- [ ] **4.2 Integration tests.** `tests/` with fixture folders (via `tempfile`) covering scan, open, and recent restore through `domain::workspace`.
- [ ] **4.3 Rewrite `docs/ARCHITECTURE.md`** for the new layout and dependency rules. Update the "Where to change behavior" list and the module table.
- [ ] **4.4 Update `AGENTS.md` and `CONTRIBUTING.md`** with the module rules (domain is window-free, views are pure, new actions add a `Message` and an `update/` handler) and the DCO requirement if adopted.
- [ ] **4.5 Dependency trim.** Check whether the direct `tokio` dependency is redundant with iced's `tokio` feature, and whether both `toml` and `toml_edit` are needed. Remove what is unused (`cargo machete` or `cargo udeps`).
- [ ] **4.6 Add `CHANGELOG.md`** and tag the first release.

## Risks

- **License compatibility.** Task 0.3 gates release. A transitive crate that is GPL-2.0-only, or has a non-OSI license, would force a replacement.
- **Relicensing is one-way.** Without a CLA (0.3b), moving to a different license later needs every contributor's consent.
- **Large moves hide regressions.** Keep moves separate from edits, and run the manual checklist after Phase 3 on macOS and Linux since automated tests do not cover appearance.
- **Merge conflicts.** `app.rs` is the hot file. Land Phase 3 quickly, on a branch with no parallel feature work.

## Suggested order

0.1–0.4 (including 0.3a and 0.3b) and 0.6 first (the blocking items), then Phase 1, then Phase 2, then Phase 3, with the remaining Phase 0 and Phase 4 tasks interleaved.
