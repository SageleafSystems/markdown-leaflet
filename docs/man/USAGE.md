# Using Markdown Leaflet

## Keyboard shortcuts

| Action                      | Shortcut                  |
| --------------------------- | -------------------------- |
| Open file                   | Ctrl/⌘ O                   |
| Open folder                 | Ctrl/⌘ Shift O             |
| Close current               | Ctrl/⌘ W                   |
| Print                       | Ctrl/⌘ P                   |
| Toggle Files sidebar        | Ctrl/⌘ B                   |
| Toggle right gutter         | Ctrl/⌘ Alt B                |
| Toggle minimap              | Ctrl/⌘ Shift M              |
| Toggle frontmatter          | Ctrl/⌘ Shift Y             |
| View source                 | Ctrl/⌘ Alt S                |
| Zoom in / out / reset       | Ctrl/⌘ = / Ctrl/⌘ - / Ctrl/⌘ 0 |
| Show Outline                | Ctrl/⌘ Alt 1                |
| Show Details                | Ctrl/⌘ Alt 2                |
| Cycle Outline / Details     | Page Up / Page Down         |
| Cycle Files / Recent        | Ctrl/⌘ Shift Page Up / Ctrl/⌘ Shift Page Down |
| Find in document            | Ctrl/⌘ F                   |
| Next / previous match       | Ctrl/⌘ G / Ctrl/⌘ Shift G   |
| Focus folder search         | Ctrl/⌘ Shift F               |
| Move through visible files  | ↑ / ↓                       |
| Rename selected file or folder | F2                      |
| Move selected file or folder to Trash | Delete or Ctrl/⌘ Backspace |
| New Markdown file            | Ctrl/⌘ N                   |
| Scroll preview a page       | Ctrl/⌘ Page Up / Ctrl/⌘ Page Down |
| Scroll preview a line       | Ctrl/⌘ ↑ / Ctrl/⌘ ↓          |
| Select all preview text     | Ctrl/⌘ A                   |
| Copy selected text          | Ctrl/⌘ C or Ctrl Insert     |
| Find the selected text      | Ctrl/⌘ E                   |
| Edit document               | E                           |
| Hide or restore panels      | Enter                       |
| Full screen                 | F11                         |
| Save / Undo / Redo          | Ctrl/⌘ S / Ctrl/⌘ Z / Ctrl/⌘ Shift Z (Windows/Linux: Ctrl Y also redoes) |
| Show keyboard shortcuts     | Ctrl/⌘ /                   |
| Reload theme                | Ctrl/⌘ Shift R              |
| Quit                        | Ctrl/⌘ Q                   |

**Selecting text:** drag to select, shift+click to extend, double-click for a word, triple-click for a paragraph. Right-click for copy, select, find, and link actions. On Linux, a selection also fills the primary selection — middle-click pastes it elsewhere.

## Other behavior

- Files and Recent name the open workspace above the list, with your home folder as `~`. A path too
  long for the sidebar drops folders from its middle (`~/…/notes`); hover it to see all of it.
- Folders start collapsed.
- Folder search matches filenames or relative paths; selecting a result expands its ancestor folders.
- View > Show Frontmatter (Ctrl/⌘ Shift Y) shows a document's frontmatter block, as written, above
  the preview. View > Show Line Numbers puts each block's starting source line beside it. Both are
  off until you turn them on, and are remembered. They apply to the Markdown preview only, not to
  Source view, editing or print. The frontmatter header is not selectable or searched by Find.
- Find highlights matches in rendered text, wraps at the ends, and closes with Escape.
- A fenced code block marked `mermaid` draws as a diagram in the Markdown preview, matching the
  current theme and zoom; it shrinks to fit the column but never enlarges past its natural size.
  Right-click a drawn diagram for Show Source and Copy Source, or a diagram shown as source for
  Show Diagram; the choice lasts while that document stays open (including a live reload of the
  same file) and resets when you open a different one. A diagram that fails to render shows its
  source with a short reason instead.
- In document view, Enter temporarily hides the gutters and minimap; press Enter again to restore their previous state. If all three were already hidden, Enter opens Files instead. F11 independently toggles the native fullscreen window and centers a readable text column; Up, Down, Page Up, and Page Down scroll the document while fullscreen.
- Open documents are checked for edits every ~600 ms; open folders are rescanned every ~3 s.
- Recent paths are stored locally in the OS configuration directory. With a folder open, Recent
  splits into the current workspace's own entries, newest first, and a second group below for
  every other workspace, styled like the git status card. Picking an entry opens it and leaves
  the sidebar as it is: Recent stays showing, and Files has the entry expanded, selected, and
  scrolled into view when you switch to it. A hidden sidebar stays hidden. Rows keep their places
  while Recent is showing; the new order appears the next time you switch to it. Picking another
  workspace's entry (from the panel, Enter, the File menu, or the macOS Recent menu) asks first,
  since it closes the current workspace. With no workspace open it opens at once. Finder, the
  command line, a dropped file, the Open pickers, and Retry never ask, and show Files. Up and
  Down move through both groups in the order shown.

## The app menu

The app menu includes About and Quit; File has open, recent, and close actions; View has panel and appearance controls; Help lists shortcuts. macOS uses the native menu bar, while other platforms show these menus in the window.

While an in-window menu is open, Escape closes it. Navigation and editing shortcuts wait until the menu closes. Global shortcuts, including Open file, Open folder, Quit, panel controls, and Show keyboard shortcuts, remain available.

Use `--config-path` to locate `config.toml`.
