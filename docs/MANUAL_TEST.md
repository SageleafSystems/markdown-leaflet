# Desktop release check

Run this on a real Linux desktop and a real macOS desktop before describing either as verified. Record the OS version, Rust version, result, and any screenshot or issue link. Use a disposable folder so reload and delete tests cannot affect personal notes.

1. Build and launch with `cargo run --locked -- path/to/test-folder`. Confirm the window opens, the folder appears, and a nested Markdown file can be selected.
2. Open a Markdown file with the file dialog and with a path argument. Confirm Files remains visible, rooted at that file's parent, the opened file is highlighted, and sibling Markdown files can be selected. Check headings, code blocks, links, the outline, and heading jumps.
3. Open a folder through the dialog. Expand and collapse nested folders, search by filename and relative path, and use Arrow Up/Down to highlight visible files and folders. Use Arrow Right/Left to expand/collapse a highlighted folder and move to its parent; Tab should toggle a highlighted folder. Move rapidly through several files: only the final file should open after a short pause; mouse clicks should open immediately.
4. Edit the selected Markdown file externally. Confirm its content updates. Add and remove a Markdown file in the open folder and confirm the list updates.
5. Open a missing recent path and an unreadable or removed file. Confirm the error explains the problem and the app remains usable.
6. Confirm Files stays in the left gutter and Outline and Details appear as icon-and-label tabs in the right gutter. Use the single right-gutter toolbar button to hide and reveal the active tab, and confirm Ctrl/⌘+Alt+B does the same from the keyboard. Switch tabs by click, Ctrl+Page Up/Down, and Ctrl/⌘+Alt+1 (Outline) / Ctrl/⌘+Alt+2 (Details), including when the gutter is hidden — the direct-access chords should also reveal it. Hover each resize zone and confirm its full-height, subtle orange handle and adjacent edge cue appear and clear on exit; the other three card edges should keep their normal border. Drag both handles and confirm each width changes independently. Resize through wide, medium, and narrow widths. Check the toolbar, tabs, search field, details, and document remain reachable; the narrow gutter should overlay the document. Confirm the document name is absent from the app toolbar. Check the footer's subtle background and top divider, file and heading counts (including filtered counts), and Markdown Leaflet version.
7. Restart once in light appearance and once in dark appearance. Check text contrast, focus visibility, and icon legibility.
8. Try Open With using an editor installed on that machine. Check Share copies the raw Markdown source. Verify the documented shortcuts, including quit.
   In a document with repeated words in headings, paragraphs, styled text, lists, tables, and code, press Ctrl/⌘F. Confirm the count and highlight, Enter and Ctrl/⌘G advance, Shift+Enter and Ctrl/⌘Shift+G go back, navigation wraps, Escape closes Find, and Ctrl/⌘Shift+F focuses folder search. Switch files and edit the selected file externally; confirm Find results reset or update as appropriate.
9. Open App → About and confirm the new app icon is clear against both light and dark dialog surfaces. Open Help → Keyboard Shortcuts both by menu and with Ctrl/⌘+/; confirm the wider dialog lists every group (App, Files, Panels, Find, Navigation) and scrolls without clipping at a short window height; dismiss each with Close and Escape. On Linux, check the View and Help menu rows all show a shortcut hint matching the dialog, and that the app icon appears in the window or taskbar while running. On macOS, open each native menu and confirm the shown accelerators match. Use File to open a file and folder, revisit a recent location, and close the current location. Use View to show each panel, and confirm Ctrl/⌘+Shift+R reloads the theme the same as View → Reload Theme. Check the native menu on macOS and the menu above the toolbar on Linux. The macOS Dock icon needs a packaged `.app` and is tracked separately in the roadmap.
10. With a disposable config, set `appearance = "paper"` and override `file_icon` in `[theme.paper]`. Use View → Reload Theme and check the icon color. Introduce an invalid color in `[theme.slate]`; reload should report an error and retain the last valid appearance. Fix it and reload. Switch among System, Slate, Harbor, Nightfall, Linen, and Paper; confirm the selection survives restart and the saved TOML preserves other settings and comments.
11. Selection and context menu. In a document with headings, styled text, a link, a list, a table, and a code block: drag across a paragraph into the next block and confirm the highlight follows; Ctrl/⌘C and paste elsewhere match it. Click once, then shift+click below and above the first click. Double-click a word and triple-click a paragraph. Click blank space beside the text to clear, and press Escape to clear. Press Ctrl/⌘A, then type in the find box and confirm Ctrl/⌘A there selects only the box's text. Drag past the bottom and top edges of the preview and confirm it scrolls and keeps extending. Select a word and press Ctrl/⌘E; Find opens with that word. Right-click text, a link, and blank space: check enabled and disabled items, Open Link, Copy Link Address, and Copy Markdown Source; right-click near each window edge and confirm the menu stays on screen; dismiss by click-away, right-click, and Escape. On Linux, select text and middle-click paste into another app. Click a link without dragging and confirm it still opens.

### Breakpoint sweep

Open a folder with both gutters open (Files and Outline). Drag the window edge slowly from about 1400 px down to 400 px and back, then confirm at 1400, 1120, 1119, 900, 720, 719, 560, 489 and 400 px:

- 1120 and above: both gutters dock while the preview keeps 420 px; below that only the active gutter shows. Growing the window, the second gutter appears at 1120. Shrinking, two docked gutters hold until 1088 px, then one gives way; jitter the window edge across 1120 and confirm nothing flickers. At 719 and below Files becomes a one-row chip strip above the preview (it scrolls sideways, follows the toolbar search, and the toolbar Files button hides and shows it) and the right gutter overlays the preview beneath the strip. Selecting a chip opens the file; arrow keys still move the selection. A selected chip far along a long list is not scrolled into view.
- Toolbar: one row at 900 and above (fixed-width search); search on a second row from 560 to 899; search and Open With on the second row below 560.
- Open buttons (file, folder, recent clock) follow Back/Forward: in the nav header while Files is docked, in the toolbar when it is closed, in the compact strip layout, and alone on the welcome screen. File and folder open their pickers; the clock opens a menu of recent files and folders (icon plus name) styled like the right-click menu, placed under the button, closing on click-away, Escape, or a pick. With no recents it shows a disabled "No recent items". There is no "Open…" control left.
- On Linux, File → Open Recent opens beside the menu at 490 and above and replaces it below.
- The toolbar toggle states and View menu checkmarks match the gutters actually on screen. With both open at 1400 and Outline active, "Hide file list" hides Files on the first click.
- At about 900 px with Files and Outline both open (one showing), click the toolbar button of the gutter in view. Nothing should take its place; the other gutter stays closed until you open it.
- At about 900 px with Outline showing and Files open behind it, type in the toolbar search: the first character brings Files forward. Switch back to Outline and keep typing; Files must not return. Clearing the field also leaves the panels alone.
- Set the left gutter to 480 px and shrink to 800 px: the gutter narrows to keep the preview at 420 px, then returns to 480 px at 1400 px.
- Resize the window while dragging a divider; the divider never lets the preview fall below 420 px.

### Gutter resize check

Use a disposable document with both gutters open. At approximately 1400, 1120, 900, 720, and 600 px window widths, check the visible gutters and preview. Also set widths so both gutters nearly consume the 420 px preview minimum.

1. In both light and dark appearances, confirm the 8 px target, which lies inside the card against its edge facing the preview, has no visible orange cue at rest. Hover anywhere in it. Confirm the resize cursor across the whole target and that a single dim 2 px orange line, running the full height of the gutter, fades in with a fast ease-in. There is no grip box, and the card's own border does not change color. The line should fade out on exit unless a drag is active, and after releasing outside the zone.
2. Press near either edge of each target without moving. Confirm no width jump. Drag both ways, leave the target while holding the button, and release outside it. Confirm continuous resizing, no loss of orange feedback during the drag, and a cleared active cue on release.
3. Release the left width near 252 px and the right near 228 px. Confirm they settle to 260 and 220 px. Release at 350 px and confirm it stays there. Check minimum and maximum widths.
4. At 1120 px with both gutters visible, drag one toward the preview until it stops at 420 px of preview. Release near an anchor that would cross this limit; confirm it is rejected and both gutters stay visible. At 900 px, confirm the single visible gutter follows the same preview limit. Below 720 px, confirm the overlay has no resize target and its stored width returns when the window widens.
5. Recheck the toolbar wrapping at 900 and 560 px, gutter tabs and reveal buttons, search, and preview navigation.

### Gutter card gradient check

In Slate, Harbor, Nightfall, Linen, and Paper, open a folder with both gutters open and look at the file card and the Outline card. By default each border should be a subtle 1px gradient, flat `border` through the middle and leaning slightly toward the accent at the top and bottom, tilted toward the bottom right, with a faint accent glow a few pixels outside it and a flat `surface` fill. Zoom into the rounded corners and the ring at 1× and 2× display scaling: there should be no seams, gaps or doubled edges where the inner fill meets the ring. Open and close each gutter and confirm the ring and glow stay crisp during the slide, and check the resize cue still reads on the card edge. Then set `[theme.gradient]` in the config (`style = "fill"`, other `angle` values such as 0 and 90, `opacity` near 0 and 1, and `glow = 0`) and use View → Reload Theme to confirm each applies to both cards; `style = "fill"` should look like a bottom-fading fill with the ordinary border.

### Images check

For a richer page, run `cargo run --locked -- .` and open `docs/fixtures/images/demo.md` from the sidebar: it mixes headings, a quote, lists, code and a table with the brand logo and icon PNGs, the small, gradient and wide fixtures, an SVG, images inside a list and a quote, and three failure cases. Open it from the repository folder, not on its own, so the brand images are inside the open root.

For the welcome screen, launch with no arguments and confirm the horizontal logo shows above the prompt in light and dark appearance, at its 320 px width, and that the prompt and buttons stay centered below it.

Run `cargo run --locked -- docs/fixtures/images/images.md` and check each section of the fixture against its heading: the 640×320 gradient at natural size; the small checkerboard not upscaled; the wide gradient shrunk to the column and re-fitting when the window or gutters resize; the SVG banner; images inside a list and a quote; and the four failure cases, each with its alt text and a reason line. In light and dark appearance, confirm the loading and failure boxes match code blocks. Edit and save `img/gradient.png` while the document is open and confirm it refreshes on the next document reload (edit the Markdown file too, since only the document's own changes trigger a reload). Use Find on `gradient` and confirm the match counter does not jump as images load. Select across an image and copy; the alt text is included. Right-click a drawn image and confirm the menu offers Open Image (opens it in the default viewer), Copy Image Path (paste it somewhere to check), and Copy Markdown Source; right-clicking text, a failure box, or empty space still shows the ordinary preview menu.

Capture one screenshot with a sample document that contains no private data, and add it to the README when both platforms have been checked. Report any unverified step rather than silently treating it as passed.

## Plain-text files check

Run `cargo run --locked -- docs/fixtures/text/notes.md`. With the default config only `notes.md` is listed. Right-click blank space in the Files list: the menu ends, after a divider, with an unchecked **Show Text Files (.txt)**; a file row's and a folder row's menus end the same way. Pick it and confirm the row now shows a checkmark and reads **Hide Text Files (.txt)** (the unchecked row has no icon either), the list gains `plain.txt`, `long-lines.txt`, `unicode.txt`, `SHOUTING.TXT`, `empty.txt` and an `only-text` folder, and `[files] show_text = true` is in the config file.

Open each: `plain.txt` shows every Markdown-looking line exactly as typed (no heading, bullets, bold, link, image or frontmatter treatment; leading spaces and the tab kept) in a monospace face with no line numbers or syntax colors; `long-lines.txt` wraps to the preview width and re-wraps when the window or a gutter resizes, and scrolls; `unicode.txt` draws accents, CJK, emoji and the box drawing; `empty.txt` shows a blank page without an error. Select across lines and copy; Find a word and step through matches; the View Source toolbar button does nothing and Outline says "No headings." In light and dark appearance the text is readable. Click the `plain.txt` link in `notes.md`: it opens in the app. Rename `plain.txt` to `plain2` and confirm it becomes `plain2.txt`.

With `plain.txt` open, switch the setting off: it stays open and listed until you open another file, and then drops out of the list; clicking the `notes.md` link now hands the file to the system's default app.

## Large folder check

Make a big tree, for example 60 folders of 50 subfolders of 20 notes, and open it from the command line, from File → Open Recent, and from the picker. The window appears at once. The footer shows "Opening “name”…" until the scan finishes, then the file count. The window can be moved, resized and clicked while it scans, and a second open started before the first finishes wins. Opening a folder that was deleted shows the error banner with Retry, and the footer clears.

## External Markdown links check

Run `cargo run --locked -- docs/fixtures/links/open-me` and open `index.md`.

1. Click the link to the file in the sibling folder. A dialog titled "Open linked file?" shows the file's name and full path, three ways to open it, and an "Always do this" checkbox. Nothing changes behind it. Escape and Cancel close it and leave the folder and document as they were.
2. Open Containing Folder: the sidebar now shows the sibling folder and `other.md` is open; Back is dimmed because the workspace changed.
3. Reopen `open-me`, click the link again, choose Open as External Document: `other.md` is shown, the sidebar still lists `open-me`, and Back returns to `index.md`.
4. Click the link, then one of the editor buttons (use one that is installed): the file opens there and the app is unchanged. An editor that is not installed shows an error banner.
5. Tick "Always do this" and choose Open as External Document. Click the link again: it opens without a dialog. Check `config.toml` now has `[links]` with `external_markdown = "document"` and that your comments are intact.
6. Choose View → Ask About External Links (the in-window menu shows a check beside it when asking is on). The dialog appears again on the next click. Edit `external_markdown` to `"folder"` by hand and use View → Reload Theme: the next click opens the folder directly.
7. The inside link and the web link behave as before, and the link to a file that does not exist reports a blocked link. Check the dialog in light and dark, at a narrow window width, and with the editor buttons wrapping to a second line.

## macOS app bundle check

Run `scripts/bundle-macos.sh dmg`. It fails if the bundle will not sign, the `Info.plist` is malformed, or the icon is missing. Then check by eye on macOS:

1. Open `target/macos/Markdown Leaflet.app` (Finder or `open`). The Dock shows the green-and-charcoal icon with the same margin as neighbouring icons, not larger. The menu bar shows Markdown Leaflet, File, View and Help while the app is frontmost.
2. In Finder, the `.app` and the `.dmg` show the icon at list, icon and Quick Look sizes. Mount the `.dmg` and confirm the Applications shortcut is beside the app.
3. Drag the app to `/Applications`, launch it, and run `./scripts/bundle-macos.sh` again; the rebuilt bundle replaces `target/macos/` only.
4. Open from Finder. With the app closed, double-click a `.md` file after choosing Open With → Markdown Leaflet (or drag it onto the Dock icon, or run `open -a "Markdown Leaflet.app" file.md`): the app launches showing that file. With the app running, repeat with a different file: it opens that file in the same window. Drop a folder on the Dock icon: it opens as a folder. Each opened path appears in File → Open Recent. Select several files and Open With: the last opens and all appear in Recent. The app is listed under Open With but is not made the default for `.md`.
5. On a second Mac, the ad-hoc build is blocked until approved in System Settings → Privacy & Security. A Developer ID build with a notarized `.dmg` opens without a warning.

## Linux AppImage check

Run `scripts/bundle-linux.sh`. It fails if the AppDir is missing the binary, icons, or desktop
entry, or if `desktop-file-validate` rejects the entry. Then check by eye on Linux, on both a
Wayland and an X11 session:

1. Copy `target/linux/markdown-leaflet-<version>-linux-x86_64.AppImage` outside the repository, `chmod +x` it, and launch it directly (no installation). Confirm it opens with no source-repository paths on `PATH` or in the working directory. In the file manager, confirm the AppImage file itself shows the app icon, not a generic one (this reads `.DirIcon` in the AppImage, not the running window).
2. Launch it with a `.md` path as the first argument, including a path containing spaces and a path containing Unicode characters: each opens that file.
3. Run `./markdown-leaflet-*.AppImage --appimage-extract-and-run`, the mode CI uses, and confirm it behaves the same as a direct launch.
4. Integrate it with the desktop (for example `./markdown-leaflet-*.AppImage --appimage-help` for a tool like `appimaged`, or extract and install the `.desktop`/icons under `scripts/install.sh`'s XDG paths). Confirm the launcher appears in the application menu with the correct name and icon, the app appears under Open With for `.md` files, and opening one from the file manager shows that file. Confirm the system's existing default Markdown handler is unchanged.
5. On Wayland: launch from the application menu after integration (step 4) and confirm the taskbar/dock shows the correct name and icon (application identity comes from `StartupWMClass`/the Wayland app id matching the desktop entry's basename, `markdown-leaflet`). Without desktop integration, a generic taskbar icon when launching the bare AppImage directly is expected on Wayland — winit has no window-icon API there, so the compositor can only resolve the icon by matching the app id against an installed `.desktop` file (see the comment on `window_settings` in `src/app/mod.rs`).
6. On X11: launch from the application menu, and separately launch the bare AppImage directly; confirm both group under the correct launcher with the correct icon (X11 gets the icon from the window itself via `WM_CLASS`, so this should work even without desktop integration).
7. Remove the desktop integration added in step 4 and confirm no stale launcher or icon remains.

Record the distribution, desktop environment, display protocol, and result for each of steps 1–7.

On Fedora 44 / Wayland, step 1 (direct launch) initially showed a generic icon for both the
file manager's `.AppImage` icon and the running window's taskbar icon. The file-manager icon
was traced to `scripts/bundle-linux.sh` writing an SVG to `.DirIcon`, where file managers
expect a raster image at that exact path; fixed by copying the root PNG instead. The taskbar
icon on Wayland without desktop integration is expected per step 5's note above and is not a
bug. After the fix, steps 1–7 all passed.

## App icon iteration

On macOS 26.6 with Rust 1.93.0, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (33 tests, including embedded PNG decoding). `bash -n scripts/build-public-snapshot.sh` and `git diff --check` passed. The app was not launched on a desktop in this session; visually check the About icon in light and dark appearance on macOS and Linux, and the running window or taskbar icon on Linux using step 9. The macOS Dock icon awaits the packaged `.app` work in the roadmap.

## Document Find iteration

Implementation checks run on Fedora 44 (Linux 7.2.15, Rust 1.99.1). The user reports that the Linux desktop check was completed before this change; the new Find behavior still needs the manual steps in item 8 on a desktop. macOS appearance and shortcut behavior remain unverified.

## Theme and menu iteration

On Fedora 44 with Rust 1.99.1, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (13 tests). A sandboxed Wayland launch could not connect to a compositor, so the visual checks in steps 9–10 remain pending on a real desktop. The macOS menu and appearance also require a macOS desktop check.

## Selection and context menu iteration

On Fedora 44 (Linux 7.2.15) with Rust 1.99.1, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (84 tests). `scripts/check-platforms.sh` linted the Linux target; the macOS and Windows targets are not installed here, so the menu refactor that un-gated macOS code is unlinted for those targets. The app launched under Xvfb without panicking, but Xvfb rendered no `iced` surface and the sandbox cannot synthesize pointer input, so every check in step 11 remains pending on a real desktop.

## Verification status for the gutter resize iteration

For the gutter resize iteration, Fedora 44 (Linux 7.2.15) with Rust 1.99.1: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (9 tests). The app launched on the host Wayland desktop with a disposable folder and `nested/sample.md`. A human hover check confirmed the grip and line fade correctly, but showed a gray card-border pixel beside the orange edge cue at the display's fractional scale. The cue was moved over the existing card border and inset by half a logical pixel to cover that pixel. The updated build launched, but the final edge appearance was not rechecked. Drag, snap, responsive widths, light/dark appearance, and macOS checks remain pending. The sandboxed launch could not connect to the compositor; a prior virtual X attempt could not render an `iced` surface (`wgpu` reported `Invalid surface`).

## Preview padding iteration (#25)

Checks pass on macOS (fmt, clippy, tests); the app launched without panicking but the layout was not inspected. On a real desktop, with both gutters open and again with both hidden, confirm: the scrollbar sits against the window edge with the right gutter hidden, and exactly as far from the right card as the card is from the window edge (8 px) when it is open; the text starts 12 px from the left card or window edge, and the resize strip lies inside each card (hovering just outside the card does not show the resize cursor); scrolling text is cut off directly at the toolbar's lower edge and the window's bottom edge with no gap; the find bar lines up with the text; and nothing overlaps the scrollbar at 1400, 900 and 600 px.

## Local images iteration

On macOS 26.6 (Darwin 25.6) with the pinned toolchain, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed. The app launched on `docs/fixtures/images/images.md` and ran 8 s without panicking, but no one has looked at the rendered window, so every check in the Images check section is pending on a real desktop, on both platforms.

## Spacing grid iteration (#31)

Controls, panels, the dialog, and the footer now take their spacing from `layout/spacing.rs` (4px grid); menus and lists keep their own named sets. Checks pass on macOS (fmt, clippy, tests) and `scripts/check-platforms.sh` lints macOS, Linux, and Windows; the layout was not inspected by eye. On macOS and Linux, in light and dark, at 1400, 900, 600, and 500 px, confirm:

1. Toolbar icon buttons, Open With, Open, and the search pill share one height and align on a single baseline. The toolbar is about 4 px taller than before. It stays on one row at 900 and above, puts search on a second row from 560 to 899, and adds Open With to that row below 560, with nothing clipped.
2. Hover each toolbar icon and confirm its tooltip sits 8 px below the button.
3. The Files, Outline, and Details tabs and the Details rows (16 px apart) look evenly spaced; gutter cards pad 12 px.
4. Menus (Linux menu bar, right-click menus, Open With list) look the same as before: tight rows, nothing shifted. The file tree, search results, outline, and the narrow-window chip strip are likewise unchanged.
5. The About and Keyboard Shortcuts dialogs, the welcome screen, and the footer line up and nothing wraps differently.

## Keybindings iteration (#23)

Dispatch, tooltip and menu-row chord hints, the Help dialog, and the README's shortcut table now all read `domain/keymap.rs`'s `defaults()` instead of carrying separate copies. On Fedora 44 (Linux 7.2.15, Rust 1.99.1), `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (122 tests, including the new keymap tests and the README drift test). `scripts/check-platforms.sh` linted only the Linux target: the aarch64-apple-darwin and x86_64-pc-windows-msvc toolchains are not installed in this environment, so `src/platform/native_menu.rs`'s new accelerator wiring (`accelerator_for`, `item_for`) is unverified by the compiler on macOS — it was checked by reading, not by building. The app was not launched on a desktop in this session, so every behavioral item below is pending on a real desktop, on both platforms:

- Ctrl/⌘+Alt+B toggles the right gutter; Ctrl/⌘+Alt+1 and +2 jump to Outline and Details and reveal the gutter if hidden; Ctrl/⌘+/ opens Keyboard Shortcuts; Ctrl/⌘+Shift+R reloads the theme — all four are new keyboard-only bindings.
- The Find bar's Enter and Shift+Enter now come from the keymap (its `on_submit` was removed): confirm both still advance/reverse the match while the bar has focus, and that nothing double-fires.
- Toolbar tooltips for the file-list and right-gutter toggles, and for Back/Forward, show their chord; the Linux View/Help menu rows show the same chords they're missing today; the Help dialog is wider, scrolls, and lists every group (App, Files, Panels, Find, Navigation) without clipping at a short window height.
- On macOS, each native menu item's displayed accelerator matches the in-app Shortcuts dialog, and pressing it from outside the app (menu bar shortcut) works the same as the in-window key handler.
