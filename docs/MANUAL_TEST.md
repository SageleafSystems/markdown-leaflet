# Desktop release check

Run this on a real Linux desktop and a real macOS desktop before describing either as verified. Record the OS version, Rust version, result, and any screenshot or issue link. Use a disposable folder so reload and delete tests cannot affect personal notes.

1. Build and launch with `cargo run --locked -- path/to/test-folder`. Confirm the window opens, the folder appears, and a nested Markdown file can be selected.
2. Open a Markdown file with the file dialog and with a path argument. Confirm Files remains visible, rooted at that file's parent, the opened file is highlighted, and sibling Markdown files can be selected. Check headings, code blocks, links, the outline, and heading jumps.
3. Open a folder through the dialog. Expand and collapse nested folders, search by filename and relative path, and use Arrow Up/Down to highlight visible files and folders. Use Arrow Right/Left to expand/collapse a highlighted folder and move to its parent; Tab should toggle a highlighted folder. Move rapidly through several files: only the final file should open after a short pause; mouse clicks should open immediately.
4. Edit the selected Markdown file externally. Confirm its content updates. Add and remove a Markdown file in the open folder and confirm the list updates.
5. Open a missing recent path and an unreadable or removed file. Confirm the error explains the problem and the app remains usable.
6. Confirm Files stays in the left gutter and Outline and Details appear as icon-and-label tabs in the right gutter. Use the single right-gutter toolbar button to hide and reveal the active tab. Switch tabs by click and Ctrl+Page Up/Down, including when the gutter is hidden. Hover each resize zone and confirm its full-height, subtle orange handle and adjacent edge cue appear and clear on exit; the other three card edges should keep their normal border. Drag both handles and confirm each width changes independently. Resize through wide, medium, and narrow widths. Check the toolbar, tabs, search field, details, and document remain reachable; the narrow gutter should overlay the document. Confirm the document name is absent from the app toolbar. Check the footer's subtle background and top divider, file and heading counts (including filtered counts), and Markdown Preview version.
7. Restart once in light appearance and once in dark appearance. Check text contrast, focus visibility, and icon legibility.
8. Try Open With using an editor installed on that machine. Check Share copies the raw Markdown source. Verify the documented shortcuts, including quit.
   In a document with repeated words in headings, paragraphs, styled text, lists, tables, and code, press Ctrl/⌘F. Confirm the count and highlight, Enter and Ctrl/⌘G advance, Ctrl/⌘Shift+G goes back, navigation wraps, Escape closes Find, and Ctrl/⌘Shift+F focuses folder search. Switch files and edit the selected file externally; confirm Find results reset or update as appropriate.
9. Open App → About and confirm the new app icon is clear against both light and dark dialog surfaces. Open Help → Keyboard Shortcuts; dismiss each with Close and Escape. On Linux, check that the app icon appears in the window or taskbar while running. Use File to open a file and folder, revisit a recent location, and close the current location. Use View to show each panel. Check the native menu on macOS and the menu above the toolbar on Linux. The macOS Dock icon needs a packaged `.app` and is tracked separately in the roadmap.
10. With a disposable config, set `appearance = "light"` and override `file_icon` in `[theme.light]`. Use View → Reload Theme and check the icon color. Introduce an invalid color in `[theme.dark]`; reload should report an error and retain the last valid appearance. Fix it and reload. Switch among System, Light, and Dark; confirm the selection survives restart and the saved TOML preserves other settings and comments.

### Breakpoint sweep

Open a folder with both gutters open (Files and Outline). Drag the window edge slowly from about 1400 px down to 400 px and back, then confirm at 1400, 1120, 1119, 900, 720, 719, 560, 489 and 400 px:

- 1120 and above: both gutters dock while the preview keeps 420 px; below that only the active gutter shows. Growing the window, the second gutter appears at 1120. Shrinking, two docked gutters hold until 1088 px, then one gives way; jitter the window edge across 1120 and confirm nothing flickers. At 719 and below Files becomes a one-row chip strip above the preview (it scrolls sideways, follows the toolbar search, and the toolbar Files button hides and shows it) and the right gutter overlays the preview beneath the strip. Selecting a chip opens the file; arrow keys still move the selection. A selected chip far along a long list is not scrolled into view.
- Toolbar: one row at 900 and above (fixed-width search); search on a second row from 560 to 899; search and Open With on the second row below 560.
- On Linux, File → Open Recent opens beside the menu at 490 and above and replaces it below.
- The toolbar toggle states and View menu checkmarks match the gutters actually on screen. With both open at 1400 and Outline active, "Hide file list" hides Files on the first click.
- At about 900 px with Files and Outline both open (one showing), click the toolbar button of the gutter in view. Nothing should take its place; the other gutter stays closed until you open it.
- At about 900 px with Outline showing and Files open behind it, type in the toolbar search: the first character brings Files forward. Switch back to Outline and keep typing; Files must not return. Clearing the field also leaves the panels alone.
- Set the left gutter to 480 px and shrink to 800 px: the gutter narrows to keep the preview at 420 px, then returns to 480 px at 1400 px.
- Resize the window while dragging a divider; the divider never lets the preview fall below 420 px.

### Gutter resize check

Use a disposable document with both gutters open. At approximately 1400, 1120, 900, 720, and 600 px window widths, check the visible gutters and preview. Also set widths so both gutters nearly consume the 420 px preview minimum.

1. In both light and dark appearances, confirm the 20 px target has no visible orange cue at rest. Hover anywhere in the target. Confirm the resize cursor across the whole target and that a single dim 2 px orange line, running the full height of the gutter, fades in with a fast ease-in. There is no grip box, and the card's own border does not change color. The line should fade out on exit unless a drag is active, and after releasing outside the zone.
2. Press near either edge of each target without moving. Confirm no width jump. Drag both ways, leave the target while holding the button, and release outside it. Confirm continuous resizing, no loss of orange feedback during the drag, and a cleared active cue on release.
3. Release the left width near 252 px and the right near 228 px. Confirm they settle to 260 and 220 px. Release at 350 px and confirm it stays there. Check minimum and maximum widths.
4. At 1120 px with both gutters visible, drag one toward the preview until it stops at 420 px of preview. Release near an anchor that would cross this limit; confirm it is rejected and both gutters stay visible. At 900 px, confirm the single visible gutter follows the same preview limit. Below 720 px, confirm the overlay has no resize target and its stored width returns when the window widens.
5. Recheck the toolbar wrapping at 900 and 560 px, gutter tabs and reveal buttons, search, and preview navigation.

Capture one screenshot with a sample document that contains no private data, and add it to the README when both platforms have been checked. Report any unverified step rather than silently treating it as passed.

## App icon iteration

On macOS 26.6 with Rust 1.93.0, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (33 tests, including embedded PNG decoding). `bash -n scripts/build-public-snapshot.sh` and `git diff --check` passed. The app was not launched on a desktop in this session; visually check the About icon in light and dark appearance on macOS and Linux, and the running window or taskbar icon on Linux using step 9. The macOS Dock icon awaits the packaged `.app` work in the roadmap.

## Document Find iteration

Implementation checks run on Fedora 44 (Linux 7.2.15, Rust 1.99.1). The user reports that the Linux desktop check was completed before this change; the new Find behavior still needs the manual steps in item 8 on a desktop. macOS appearance and shortcut behavior remain unverified.

## Theme and menu iteration

On Fedora 44 with Rust 1.99.1, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (13 tests). A sandboxed Wayland launch could not connect to a compositor, so the visual checks in steps 9–10 remain pending on a real desktop. The macOS menu and appearance also require a macOS desktop check.

## Verification status for the gutter resize iteration

For the gutter resize iteration, Fedora 44 (Linux 7.2.15) with Rust 1.99.1: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed (9 tests). The app launched on the host Wayland desktop with a disposable folder and `nested/sample.md`. A human hover check confirmed the grip and line fade correctly, but showed a gray card-border pixel beside the orange edge cue at the display's fractional scale. The cue was moved over the existing card border and inset by half a logical pixel to cover that pixel. The updated build launched, but the final edge appearance was not rechecked. Drag, snap, responsive widths, light/dark appearance, and macOS checks remain pending. The sandboxed launch could not connect to the compositor; a prior virtual X attempt could not render an `iced` surface (`wgpu` reported `Invalid surface`).
