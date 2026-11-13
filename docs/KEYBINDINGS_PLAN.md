# Keybindings plan

Status: **ready to implement.** Source: investigation of `main` at `b159595`.

## Goals

- One table of keybindings is the single source of truth for key dispatch, toolbar tooltips, menu hints, the Help dialog, and the README shortcut list.
- Add toggles for the Files sidebar and the right gutter, plus direct access to Outline and Details.
- Make bindings context-aware now, so a future edit mode can reuse or shadow keys without moving the existing ones.

## Non-goals

- No user-configurable overrides in the first pass. The schema leaves room for them (see Later).
- No edit-mode bindings yet. Only the scope, the reserved keys, and the shadowing rule are defined.

## Current state

- Key matching is hand-written in `src/app/update/keyboard.rs`.
- Shortcut labels are duplicated as string literals in `src/app/view/menu.rs`, `src/app/view/dialog.rs`, and the README. They disagree: the dialog says `Ctrl/⌘`, the menu says `Ctrl`, and the Linux View menu rows show no shortcuts.
- Toolbar tooltips carry no key hint.
- `ToggleSidebar` and `ToggleRightGutter(bool)` are mouse-only. `Ctrl+PageUp/Down` only switches the right tab, and only in folder mode.
- The macOS native menu items have no accelerators.
- Arrows and Tab are gated by iced's `captured` flag so text inputs keep them.

## Schema

New module `src/domain/keymap.rs`, with no `iced` types.

```rust
pub enum Command {
    OpenFile, OpenFolder, CloseCurrent, Quit,
    FindInDocument, FindNext, FindPrevious, FocusFolderSearch,
    ToggleFiles, ToggleRightGutter, ShowOutline, ShowDetails, CycleRightTab,
    NavUp, NavDown, NavExpand, NavCollapse, NavToggleFolder,
    ShowShortcuts, ReloadTheme,
    Dismiss,          // close the topmost menu or dialog
    CloseFind,        // close the Find bar
}

pub enum Scope {
    Global, // every mode: quit, open, gutter toggles, help
    View,   // reading mode: nav arrows, Tab to fold folders
    Edit,   // reserved; layers over View while editing
    Find,   // Find bar open
    Search, // folder search input focused
    Menu,   // an in-window menu is open
    Dialog, // About or Shortcuts dialog is open
}

pub struct Chord { key: KeyName, primary: bool, shift: bool, alt: bool }
pub struct Binding { command: Command, chord: Chord, scope: Scope, group: Group, label: &'static str }

pub fn defaults() -> &'static [Binding]
pub fn resolve(scopes: &[Scope], chord: &Chord) -> Option<Command>
```

- `Chord::display(platform)` renders `⌘⇧O` on macOS and `Ctrl+Shift+O` elsewhere.
- `resolve` takes the active scope stack, innermost first, for example `[Find, View, Global]`. The first scope with a match wins, so a narrower scope can shadow a wider one without removing it.
- `primary` means Ctrl or ⌘, as today.

### App layer

- `State::input_scopes(&self) -> Vec<Scope>` computes the stack from the current mode, Find visibility, and which input is focused.
- One adapter in `src/app/` turns an `iced` key event into a `Chord` and maps the resolved `Command` to a `Message`. It is the only place `iced` keys are touched.
- Escape and Enter come from the keymap too: `Escape` is bound to `Dismiss` in `Menu` and `Dialog` and to `CloseFind` in `Find`; `Enter` and `Shift Enter` are bound to `FindNext` and `FindPrevious` in `Find`. `update_keyboard` has no hardcoded keys.
- `input_scopes` puts the most modal scope first: `Dialog`, then `Menu`, then `Find` or `Search`, then `Edit` (when editing), `View`, `Global`. While a dialog is open, scopes beneath it are not consulted, so a stray `Ctrl+O` cannot act behind it. `Global` still resolves for `Quit`.
- iced's `captured` flag remains as a fallback so a focused `text_input` is never robbed of its keys.

### Conflict rules, enforced by tests

- Within one scope, no chord is bound twice.
- In `Edit`, every `View` chord without a `Global` equivalent is shadowed by `EditorInput` (applies once `Edit` has bindings).
- A chord in a narrower scope may shadow a `Global` one only if it is on an explicit allow-list.
- Every `Command` has at most one chord per scope.

## Default bindings

`Ctrl/⌘` is `primary`.

| Command | Chord | Scope |
|---|---|---|
| Open file | `Ctrl/⌘ O` | Global |
| Open folder | `Ctrl/⌘ Shift O` | Global |
| Close current | `Ctrl/⌘ W` | Global |
| Quit | `Ctrl/⌘ Q` | Global |
| Toggle Files sidebar | `Ctrl/⌘ B` | Global (folder mode) |
| Toggle right gutter | `Ctrl/⌘ Alt B` | Global |
| Show Outline | `Ctrl/⌘ Alt 1` | Global |
| Show Details | `Ctrl/⌘ Alt 2` | Global |
| Cycle right tab | `Ctrl PageUp/PageDown` | Global (folder mode) |
| Show shortcuts | `Ctrl/⌘ /` | Global |
| Reload theme | `Ctrl/⌘ Shift R` | Global |
| Find in document | `Ctrl/⌘ F` | View |
| Next / previous match | `Ctrl/⌘ G` / `Ctrl/⌘ Shift G` | View, Find |
| Next / previous match (bar focused) | `Enter` / `Shift Enter` | Find |
| Close Find | `Escape` | Find |
| Dismiss menu or dialog | `Escape` | Menu, Dialog |
| Focus folder search | `Ctrl/⌘ Shift F` | View |
| Move through files | `↑` / `↓` | View |
| Expand / collapse | `→` / `←` | View |
| Toggle folder | `Tab` | View |
| Select all preview text | `Ctrl/⌘ A` | View |
| Copy selected text | `Ctrl/⌘ C`, `Ctrl Insert` | View |
| Find selected text | `Ctrl/⌘ E` | View |
| Close context menu | `Escape` | Menu |

`Ctrl+B` does nothing on Linux today, and it is the common sidebar toggle in VS Code and many macOS apps. `Ctrl/⌘ /` and the Alt chords can vary by keyboard layout, so match on the logical key and verify on both desktops.

## Edit mode

Edit mode layers over the reading view in the same pane, so the scope stack while editing is `[Edit, View, Global]`. `View` bindings stay reachable unless `Edit` shadows them, and `Global` never changes.

- **Reserved global set.** These keep their meaning in every mode, so the toggles above never need to move: `Ctrl/⌘ O`, `Shift O`, `W`, `Q`, `B`, `Alt B`, `/`.
- **Expected edit-mode claims:** `Ctrl/⌘ S`, `Z`, `X`, `C`, `V`, `A`, and `F` / `G` for find and replace. `F` and `G` already mean Find in View, so Find is shared and the Find scope takes precedence while the bar is open.
- **Fallthrough hazard.** Because View sits under Edit, the View nav bindings (`↑ ↓ → ← Tab`) would fire while the user is typing. `Edit` must therefore shadow each of them with `Command::EditorInput`, a no-op that consumes the key so the editor handles it. These shadows go on the explicit allow-list, and a test asserts that every View chord without a Global equivalent is shadowed in `Edit`.
- **Reaching the file list while editing.** Needs a chord, for example `Ctrl/⌘ Shift E` to focus the sidebar. Decide when edit mode is designed.
- **Consequence of layering.** Read-only commands such as `FocusFolderSearch` and `FindInDocument` stay available in Edit unless shadowed. Whether editing should also trigger a reload poll conflict check is an edit-mode question, not a keymap one.

## Consumers

- **Dispatch:** `update_keyboard` becomes a lookup.
- **Tooltips:** `tip(label, Option<Command>)` appends the active chord, for example "Hide file list  ⌘B". Update the toolbar tooltip rule in `docs/DESIGN.md`.
- **Help dialog:** generated from `defaults()`, grouped by scope (Always, Reading, later Editing). It needs a wider panel and scrolling. It shows the scopes relevant to the current mode.
- **Menus:** Linux in-window menu rows and macOS native items (`muda` accelerators) read the same chords. This also fixes the missing View hints.
- **README:** the shortcut table is generated from the keymap, with a test that fails when it drifts.

## Steps

1. Add `domain/keymap.rs` with `Command`, `Scope`, `Chord`, `defaults()`, `resolve`, and `display`. Tests: no duplicate chords per scope, shadowing allow-list, fallthrough to `Global`, display strings per platform.
2. Add the `iced` key to `Chord` adapter and `State::input_scopes()`. Replace the whole match in `update/keyboard.rs`, including Escape and the Find bar's Enter, with a lookup. Add `Message` variants in `src/app/message.rs` for the new commands and route them in `update/mod.rs` to the matching module. Toggles must not carry state.
3. Add chord hints to toolbar tooltips and menu rows, and set accelerators on the native macOS menu.
4. Generate the Help dialog and README table from the keymap, with a drift test.
5. Update `DESIGN.md`, `ARCHITECTURE.md`, and `MANUAL_TEST.md`. Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. Record the OS and manual steps for the visible behavior.

## Later

- Optional `config.toml` overrides keyed by scope, for example `[keys.global] toggle_files = "primary+b"`. The loader validates chords, reports unknown commands and conflicts like theme errors, and falls back to defaults. Keying by scope from the start avoids a breaking change.
- Edit-mode bindings once that mode is designed.

## Decisions

- Edit mode layers over View in the same pane, as described above.
- Escape and Enter are keymap bindings, scoped as in the table, not special cases.
