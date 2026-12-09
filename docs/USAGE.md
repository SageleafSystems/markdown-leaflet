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
| View source                 | Ctrl/⌘ Alt S                |
| Zoom in / out / reset       | Ctrl/⌘ = / Ctrl/⌘ - / Ctrl/⌘ 0 |
| Show Outline                | Ctrl/⌘ Alt 1                |
| Show Details                | Ctrl/⌘ Alt 2                |
| Find in document            | Ctrl/⌘ F                   |
| Next / previous match       | Ctrl/⌘ G / Ctrl/⌘ Shift G   |
| Focus folder search         | Ctrl/⌘ Shift F               |
| Move through visible files  | ↑ / ↓                       |
| Rename selected file or folder | F2                      |
| Move selected file or folder to Trash | Delete or Ctrl/⌘ Backspace |
| Scroll preview a page       | Page Up / Page Down         |
| Scroll preview a line       | Ctrl/⌘ ↑ / Ctrl/⌘ ↓          |
| Select all preview text     | Ctrl/⌘ A                   |
| Copy selected text          | Ctrl/⌘ C or Ctrl Insert     |
| Find the selected text      | Ctrl/⌘ E                   |
| Edit document               | Enter                       |
| Save / Undo / Redo          | Ctrl/⌘ S / Ctrl/⌘ Z / Ctrl/⌘ Shift Z |
| Show keyboard shortcuts     | Ctrl/⌘ /                   |
| Reload theme                | Ctrl/⌘ Shift R              |
| Quit                        | Ctrl/⌘ Q                   |

**Selecting text:** drag to select, shift+click to extend, double-click for a word, triple-click for a paragraph. Right-click for copy, select, find, and link actions. On Linux, a selection also fills the primary selection — middle-click pastes it elsewhere.

## Other behavior

- Folders start collapsed.
- Folder search matches filenames or relative paths; selecting a result expands its ancestor folders.
- Find highlights matches in rendered text, wraps at the ends, and closes with Escape.
- Open documents are checked for edits every ~600 ms; open folders are rescanned every ~3 s.
- Recent paths are stored locally in the OS configuration directory.

## The app menu

The app menu includes About and Quit; File has open, recent, and close actions; View has panel and appearance controls; Help lists shortcuts. macOS uses the native menu bar, while other platforms show these menus in the window.

See [Configuration](CONFIGURATION.md) for `config.toml`, themes, and folder scan rules.
