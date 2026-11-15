# Development ledger

Running notes for maintainers. Newest entries last. Not part of the public snapshot (it is not in the `scripts/build-public-snapshot.sh` allowlist).

## Decisions

| Date | Decision | Why |
| --- | --- | --- |
| 2026-11-10 | License: **GPL-3.0-or-later**, copyright Sageleaf Systems | GPL-2.0-only cannot include Apache-2.0-only code and cannot combine with GPLv3/AGPL. GPLv3 accepts the MIT/Apache dependency tree. |
| 2026-11-10 | Contributions use the **DCO** (`git commit -s`), no CLA | Simple for contributors. Consequence: no proprietary relicensing later without every contributor's consent. |
| 2026-11-10 | Sageleaf Systems confirmed it holds all rights to the code and hand-drawn icons | Required before publishing. Get this in writing for the public repo. |
| 2026-11-10 | Window-free code lives in `src/domain/`, not `src/core/` | A module named `core` shadows the standard `core` crate. |
| 2026-11-10 | `domain::document` and `domain::outline` keep using `iced::widget::markdown` types | Replacing the parser is large for little gain; documented in `docs/ARCHITECTURE.md`. |
| 2026-11-10 | `ErrorNotice` keeps the `Message` to replay on retry (no separate `Retry` enum) | It is the Elm-style retry and a second enum would duplicate `Message`. |
| 2026-11-10 | Cross-module items use `pub(crate)`; no `use super::*` outside tests | Explicit imports; the binary crate has no external API. |

## Work log

Plan and task status: [docs/REFACTOR_PLAN.md](docs/REFACTOR_PLAN.md).

- **Phase 0** (licensing, hygiene): `LICENSE`, SPDX headers, `deny.toml`, Cargo metadata, DCO in `CONTRIBUTING.md`, docs moved under `docs/`, `rust-toolchain.toml`, `[lints]`, `.editorconfig`, dependabot, CI pinned by SHA with `rust-cache`, `cargo deny` and rustdoc jobs.
- **Phase 1** (cycles): `MenuAction` to `actions.rs`; `ScanRules` replaces `&Config` in `walk`; `config/` no longer imports `iced` or `theme` (`Appearance::from_config` lives in `ui/theme.rs`); gutter types to `gutter/`.
- **Phase 2** (domain): `domain/{find,workspace,editors}`, `platform/{dialogs,opener}`, typed errors with `thiserror`, `human_size` with its tests.
- **Phase 3** (split `app.rs`, 2,735 lines): `app/{state,message,subscription}`, `app/update/*` handlers routed from `update/mod.rs`, `app/view/*`, `ui/` widgets, `GutterState`/`NavState`/`MenuState`, `is_highlighted` in `domain/folder.rs`.
- **Phase 4** (not started): state-transition tests for `update`, integration tests with temp-dir fixtures, dependency trim (`tokio`, `toml` vs `toml_edit`), `CHANGELOG.md`, release tag.

Gates for every commit: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, plus `cargo clippy ... --target x86_64-unknown-linux-gnu` (installed locally) because many items are `cfg(target_os = "macos")`-gated, and `cargo deny check licenses sources`.

## Open issues

### macOS menu bar missing (resolved 2026-11-15, #52)

- **Symptom:** reported 2026-11-10: no File, View or Help menus on macOS.
- **Cause and fix:** winit 0.30.13 replaces the main menu in `applicationDidFinishLaunching`, so the menu is installed on the first `NativeMenuTick` (`a1e4c32`) instead of in `State::new`.
- **Check:** on macOS 26.6 `NSApp.mainMenu` held Markdown Preview, File, View and Help several seconds after launch (via `lldb`), and the maintainer confirmed the native menu bar shows correctly. No code change was needed; the earlier report predated or outlived the fix.
