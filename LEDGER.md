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

### macOS menu bar missing (unresolved)

- **Symptom:** running on macOS shows no File, View or Help menus (reported 2026-11-10, after the refactor and after commit `a1e4c32`).
- **Found:** winit 0.30.13 replaces the main menu in `applicationDidFinishLaunching`, after `State::new` had already installed muda's menu. A temporary in-process probe (`NSApp.mainMenu`) showed our four menus right after install and a single default `NSMenuItem` by the first poll tick.
- **Fix tried:** `a1e4c32` installs the menu on the first `NativeMenuTick`. The same probe, run in a scratch copy, showed `["Markdown Preview", "File", "View", "Help"]` at ticks 1, 20 and 40.
- **Status:** the maintainer still sees no menus on macOS after this fix, so the probe result does not match what is on screen. Not a confirmed regression from the refactor (the install timing predates it), but not ruled out. The original commit was never built for comparison.
- **Next ideas:**
  - Run the built binary as a `.app` bundle (the roadmap item "Package a macOS `.app`" was never done) and see whether the bar differs from a bare binary.
  - Check whether the in-progress app-icon change (`iced::window::Settings`) alters launch order.
  - Bisect from `60331eb` with `cargo run -- docs`, clicking the window to activate it.
  - Re-run the probe checking `NSApp.mainMenu` vs `NSApp.menu` titles after a window focus change, and check macOS 26 menu-bar behavior for apps whose activation policy flips after start.
  - Screen capture was not available to the agent: needs Screen Recording permission for the terminal and a Bash permission rule.

### Other

- Linux not yet checked at runtime (in-window menu). Clippy passes for `x86_64-unknown-linux-gnu`; the GUI has never been launched on Linux. See `docs/MANUAL_TEST.md`.
- `docs/internal/OPEN_SOURCE_PLAN.md` still lists publication steps (repository owner, secret scan, snapshot rebuild) that are not done.
- Untracked or uncommitted work at the time of writing belongs to the maintainer: app icon (`assets/brand/`, `src/app/mod.rs`, `view/dialog.rs`, `Cargo.toml`), `docs/nav-history.spec.md`, `scripts/install.sh`.

## Tooling notes

- `cargo install cargo-deny --locked` for the license check.
- Linux target check from macOS: `rustup target add x86_64-unknown-linux-gnu`, then `cargo clippy --locked --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`.
- Do not run `cargo fix` on macOS in this repo: it deletes imports that are used only under `cfg(not(target_os = "macos"))`.
- Test fixtures canonicalize temp paths (`/var` is `/private/var` on macOS).
