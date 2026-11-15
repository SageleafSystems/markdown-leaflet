## Naming New Files and Folders (spec, follow-up to #38)

Status: implemented. Decisions from review are in section 11.

### 1. Problem

#38 created `Untitled.md` and `New Folder/Untitled.md` immediately, with no chance to name them. The user must be able to name the item as part of creating it.

### 2. Decision: inline edit vs. dialog

| | Inline row in the tree | Modal dialog |
| --- | --- | --- |
| Feel | Matches Finder, VS Code, Explorer; you see where it will land | Interrupts; location is stated in text only |
| Layouts | Needs the tree; the compact top strip has none | Works in every layout |
| Cost | A draft row injected at the right depth and scroll position, focus handling, blur rules | Reuses the in-app `Dialog` overlay; text input and an error line |
| Validation | Message must sit beside a row | Natural error line |

**Recommendation: inline in the tree, with the dialog as the fallback** when no tree is visible (compact `Strip` placement, or Files hidden). Both share one model and one validator (sections 3 and 4), so the fallback is a second view, not a second feature. If that is too much for one pass, ship the dialog alone first: it is the smaller change and covers every layout.

### 3. Model (pure, in `domain/create.rs`)

```text
NewItem { kind: File | Folder, parent: PathBuf, text: String }
```

- `State::nav.draft: Option<NewItem>`. At most one draft; starting another replaces it.
- **Nothing touches disk until commit.** Cancel leaves no stray `Untitled.md`. (This replaces #38's create-immediately behavior.)
- Default text: `Untitled` for a file (the `.md` is shown as a fixed, non-editable suffix hint, or added on commit, see below), `New Folder` for a folder. Initial selection covers the whole text so typing replaces it.
- The "unique name" logic from #38 (`Untitled 2`) now seeds the default text only; it no longer decides the final name.

### 4. Validation (pure, tested without `iced`)

`validate(parent, kind, text) -> Result<PathBuf, NameError>`:

1. Trim surrounding whitespace. Empty → `Empty`.
2. Reject path separators (`/`, `\`) and the names `.` and `..` → `InvalidChars`. Reject characters Windows forbids (`<>:"|?*`, control characters) on every platform, so a folder stays portable. Reject a trailing dot or space and Windows reserved names (`CON`, `NUL`, `COM1`…).
3. File only: if the name has no supported Markdown extension, append `.md`. If it has one (`.md`, `.markdown`, and the rest of `ScanRules`' list), keep it. Any other extension (`notes.txt`) would create a file the tree never lists, so it is **rejected** with "Name must end in .md" rather than silently renamed. Open question 1.
4. Resulting path already exists (case-insensitively on macOS and Windows) → `Exists`, naming the clash. No auto-numbering at commit; the user chose the name.
5. Length over 255 bytes → `TooLong`.

The error shows live beside the field and disables commit; it never closes the editor.

### 5. Interaction

**Start** (unchanged entry points): New button, blank-space menu, folder menu. The target folder is expanded so the draft row is visible, and the tree scrolls it into view.

**Inline row** (placed first among its siblings, as Finder and VS Code do, files after folders):

- A row at the parent's depth + 1 (root: depth 0), with the file or folder icon and a focused `text_input` (`Id` `new-item-name`) in place of the label.
- Enter: validate; on success create (file: empty file; folder: directory *and* a blank `Untitled.md` inside, since the tree lists only folders holding Markdown, see Open question 2), clear the draft, then open the new file via the existing `show_created` path.
- Escape: cancel, no disk change.
- Click elsewhere (blur): **cancel**, as in VS Code, unless the text is valid, in which case **commit**. Open question 3.
- Any navigation that changes the tree under the draft (opening another folder, closing the document) cancels it.

**Dialog fallback**: `Dialog::NewItem`, title "New Markdown File" or "New Folder", the parent shown as a relative path, one text input, an inline error line, **Create** (disabled while invalid) and **Cancel**. Enter and Escape behave as above. `Dialog` stops being `Copy` or the draft lives in `NavState` and the dialog just reads it; prefer the latter.

### 6. Keyboard and focus

- While a draft is open, key handling must not leak: arrow keys, Tab, and the file-list shortcuts move the cursor in the field, not the tree. Add a `Scope` for it (the keymap already reserves a folder-search scope; this is the same mechanism) with only Enter and Escape bound, resolved ahead of `View` in `State::input_scopes`.
- On open, focus the field via `iced::widget::operation::focus`; on close, return focus to nothing (the tree is not text-focusable).
- Escape precedence: draft before find bar before context menu closes, matching the existing "innermost first" order in `input_scopes`.

### 7. Interaction with folder polling

The 3 s rescan (`FolderScanned`) must not disturb the draft: the draft is not in `files`, so a rescan cannot delete it, and the tree re-renders around it. If the parent folder disappears from disk, cancel the draft with the usual "Folder is unavailable" notice.

### 8. Failure modes

- Create fails (permissions, disk full, folder removed): keep the editor open, show the OS error on the field's error line, do not use the global banner.
- Folder created but its inner `Untitled.md` fails: remove the empty folder, then report the error as above.

### 9. Tests

- Pure: `validate` table tests for every rule in section 4, including case-insensitive clash and Windows reserved names; default-text seeding.
- State: start sets a draft and expands the parent; Escape clears it with no filesystem change; Enter on a valid name creates the file and selects it; Enter on an invalid name keeps the draft; a rescan leaves the draft intact; opening another folder cancels it.
- Manual (record OS): inline row placement at root and nested depth; scroll-into-view in a long tree; focus and text selection on open; click-away behavior; dialog fallback in a window under 720 px.

### 10. Out of scope

Renaming and deleting existing items (separate issues; the draft row and `validate` are built to be reused for rename), drag-and-drop, templates, and creating files with non-Markdown extensions.

### 11. Decisions

1. A typed non-Markdown extension is **rejected**.
2. New Folder keeps creating `Untitled.md` inside the folder; the tree is unchanged.
3. Click-away on a valid name **commits** it (without opening the file, so the click's own target wins); on an invalid name it discards. Escape cancels.
4. Inline in the tree, with the dialog as the fallback, in one pass. The dialog is chosen at render time (`State::draft_inline`), so resizing the window, searching, or collapsing the folder moves the draft between the two without losing the text.

Implementation notes: a name that clashes only by case is caught by the filesystem check, so it is rejected on macOS and Windows and allowed on Linux. Scroll-into-view applies to a draft at the root (the list snaps to the top); a nested draft opens right under the folder that was just clicked.

### 12. Revisions after first use

- **Placement.** The field is not an inline tree row. It sits in the nav's footer above the New button, with a caption saying where the item will go. Section 5's "inline row" now means that footer field; the dialog fallback is unchanged and applies whenever the Files gutter is not docked. Section 7 follows: the draft is never in the tree, so a rescan cannot touch it. The field's corners match a file row's highlight (`theme::ROW_RADIUS`).
- **New button.** Shrink-wrapped and left-aligned. On hover or press it fills with the full accent (`theme::create_button`), which is reserved for buttons that create. It is text only ("+ New"), because an icon's colour can't follow the hover state.
- **Rename (files).** Right-click a file, Rename…. It reuses the draft and the footer field, starting from the current name with the stem selected. The same validator runs; keeping the name, or changing only its case, is allowed. Renaming the open file reopens it under the new name and repoints history. Clicking away from an unchanged name just closes it.
- **Delete (files).** Right-click a file, Move to Trash, then confirm. The file goes to the system Trash, not permanent deletion. Folders can't be renamed or deleted yet, and there are no keyboard shortcuts (F2, Delete) yet; those would be keymap entries.

### 13. Revisions, round three

- **Rename is always in place.** The name field replaces the row being renamed, at the row's indent, for files and folders alike. Only new items use the footer field. Both fall back to the dialog when the Files gutter is not docked.
- **Folders.** A folder can be renamed or moved to the Trash only if every file inside, at any depth, is Markdown (`.md`, `.markdown`, `.mdown`, `.mdx`). OS junk files (`.DS_Store`, `Thumbs.db`, `desktop.ini`) are ignored; symlinks and anything unreadable count as other files. When blocked, both menu rows are disabled and show an (i) icon; hovering it explains why and names the first offending file. The reason also appears as the error banner if F2 or Delete is pressed on such a folder. Renaming a folder moves everything inside it and repoints the list, cursor, expanded folders, and history.
- **Shortcuts.** F2 renames; Delete, or Ctrl/⌘ Backspace, moves to the Trash. They act on the highlighted file or folder, and do nothing while a menu or dialog is open or a name is being typed.
