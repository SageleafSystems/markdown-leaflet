## Navigation History Behavior

### 1. Navigation Model

Implement a single, session-based navigation history that tracks document navigation across both internal and external Markdown files.

Navigation should behave like a web browser, allowing users to move backward and forward through previously visited documents.

Each history entry should contain:

- **File path:** Absolute, normalized path identifying the document.
- **Document type:** Internal or external, based on its relationship to the currently opened folder.
- **Scroll position:** Last known reading position within the document.
- **Anchor:** Optional heading or fragment identifier.
- **Timestamp:** Time the navigation entry was created.

History is maintained in memory for the current application session. It is not persisted to the TOML configuration.

### 2. Creating History Entries

Create a new history entry when the user:

- Follows a Markdown link to another document.
- Selects a different document from the file navigator.
- Opens an external Markdown document.
- Follows an anchor link within the current document that changes the reading location.

Do not create a new history entry when:

- The current document is re-rendered or refreshed.
- The user scrolls within the document.
- The user follows a link that resolves to the exact same document and anchor already active.
- The user navigates using the Back or Forward buttons.
- The application restores a document's scroll position.

Before leaving a document, update its active history entry with the current scroll position.

### 3. Back and Forward Navigation

**Back**

- Move to the previous entry in the navigation history.
- Activate the associated document.
- Restore its recorded scroll position or anchor.
- Update the active file selection in the navigator or external documents group.

**Forward**

- Move to the next entry in the navigation history.
- Restore the document and its reading position.
- Update the active file selection accordingly.

Both controls should be disabled when navigation in their respective direction is unavailable.

Navigation must not create additional history entries when restoring an existing entry.

### 4. Branching History

When the user navigates backward and subsequently opens another document, discard the forward history.

Example:

`A → B → C → Back to B → D`

The resulting history becomes:

`A → B → D`

Document C is no longer accessible through Forward, although it remains available through the file navigator or external documents group.

### 5. Internal and External Documents

History must work seamlessly across documents regardless of their location.

Example:

`Internal A → External B → Internal C`

Pressing Back from C should restore External B without displaying the external-file confirmation dialog again.

Additional rules:

- Previously approved external documents should reopen automatically through history navigation.
- History navigation should not change the currently opened folder.
- If an external document was previously closed, restoring its history entry should reopen it in the external documents group.
- Opening a document from history should update its active state in the appropriate navigation group.
- If the user explicitly chooses **Open Containing Folder**, treat that action as a workspace change rather than ordinary document navigation.

### 6. Scroll Position and Anchors

Preserve reading context when navigating between documents.

- Record the current scroll position before leaving a document.
- Restore the recorded position when returning through history.
- For heading anchors, navigate to the specified heading.
- Prefer restoring the exact scroll position when revisiting an existing history entry.
- For newly opened documents without an anchor, begin at the top.
- If an anchor no longer exists, fall back to the stored scroll position or the top of the document.

Scroll restoration should occur after the Markdown content has rendered and layout is ready.

### 7. Missing, Moved, or Deleted Files

If a history entry references a file that no longer exists or cannot be accessed:

- Display a non-destructive error indicating that the document is unavailable.
- Preserve the existing history.
- Allow the user to continue navigating Back or Forward.
- Do not silently remove the entry or redirect to another document.

### 8. Workspace Changes

When the user opens a different folder as the active workspace:

- Clear the existing navigation history.
- Initialize a new history for the new workspace when a document becomes active.
- Clear the previous workspace's external documents group.
- Preserve application-level preferences stored in TOML.

This keeps navigation history scoped to the active workspace and avoids unexpected transitions between unrelated folders.

### 9. Keyboard and UI Behavior

Provide navigation controls consistent with familiar browser conventions.

- **Alt + Left Arrow:** Navigate Back.
- **Alt + Right Arrow:** Navigate Forward.
- Disable unavailable navigation controls.
- Provide accessible labels and tooltips.
- Ensure the buttons are keyboard-focusable when enabled.
- Do not intercept these shortcuts while a text input or editor is actively handling them.

### 10. Acceptance Criteria

- Internal and external Markdown documents share one navigation history.
- File navigator selections create history entries.
- Heading-anchor navigation creates history entries when the location changes.
- Back and Forward restore the correct document and reading position.
- History navigation never creates duplicate entries.
- Navigating after going Back discards forward history.
- External-file confirmation dialogs do not reappear during history restoration.
- External documents reopen when restored from history.
- Missing files do not corrupt navigation history.
- Changing the active workspace resets navigation history.
- Keyboard shortcuts and disabled button states work correctly.
- History is session-only and does not modify TOML configuration.

### Implementation Recommendation

Use a browser-style history stack with a current-position index.

```
interface NavigationEntry {
  filePath: string;
  documentType: "internal" | "external";
  scrollPosition: number;
  anchor?: string;
  timestamp: number;
}

interface NavigationHistory {
  entries: NavigationEntry[];
  currentIndex: number;
}
```

Maintain a single source of truth for the active history entry. Document activation, file navigator selection, external document highlighting, and scroll restoration should all derive from that entry.

Keep navigation history independent of the Markdown renderer so that rendering updates do not accidentally mutate navigation state.

One important design distinction: Navigation history represents where the user has been, while the file navigator and external documents group represent what the user can currently access. These should remain separate systems, synchronized through document activation.
