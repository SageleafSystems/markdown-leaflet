---
id: TASK-012
title: 'feat(edit): Add an official edit mode for .md and .txt files (gitea #84)'
status: Done
assignee: []
created_date: '2026-12-02T12:31:49Z'
updated_date: '2026-12-02T16:57:26Z'
labels:
  - Kind/Enhancement
  - Priority/Medium
dependencies: []
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#84.

- editing should feel nappy and fast. highly performant.
- standard keybinds should be respected for each platform
- ESC exits edit mode. ENTER or TAB (proposed) enters edit mode
- new icons should appear like Save and Undo in the appropriate button zone contextually
- when in edit mode. a border using the accent color should tween in around the markdown preview area to denote edit mode is on. The edit button should also highlight.
- changes aren't persisted until saved; originals should not be modified until saved.

---

# **GitHub Issue #84: Official Edit Mode for&#x20;**`.md`**&#x20;and&#x20;**`.txt`**&#x20;Files**

Agent-ready implementation specification

**Feature:** `feat(edit): Add an official edit mode for .md and .txt files #84`

**Application:** Markdown Preview (Rust / Iced)\
**Priority:** High\
**Scope:** Native source editing, explicit persistence, platform-aware keyboard behavior, contextual UI controls, and document safety.

This specification is intended for an engineering agent working in the existing repository. The agent must inspect the current architecture before implementation and reuse established patterns wherever practical.

The objective is to introduce a capable source editor without compromising the application's primary identity as a fast, lightweight document viewer.

## **1. Product requirements**

### **1.1 Core behavior**

The application operates in two primary document modes:

- **Preview mode:** Displays rendered Markdown or plain text. This is the default mode when opening a document.
- **Edit mode:** Replaces the preview surface with an editable source-text surface. The editor occupies the same document viewport.

Entering edit mode must not create a new window, open an external editor, or navigate away from the current document.

The editing experience must feel immediate. Typing, selection, cursor movement, undo, and redo should not depend on Markdown parsing or filesystem operations.

### **1.2 Non-negotiable requirements**

1. Editing must operate on an in-memory buffer.
2. The original file must remain unchanged until an explicit save.
3. `Esc` exits edit mode without discarding changes.
4. `Enter` activates edit mode when the document preview has keyboard focus.
5. `Tab` retains its standard focus-navigation behavior outside the editor.
6. The active edit state must be communicated visually through an accent border and highlighted edit button.
7. Save and Undo controls appear contextually.
8. Native keyboard shortcuts must be respected on each supported platform.
9. Unsaved changes must survive preview/edit transitions.
10. External filesystem changes must never silently overwrite dirty buffers.

### **1.3 Out of scope**

The following are not required for #84:

- WYSIWYG Markdown editing
- Syntax highlighting
- Language Server Protocol
- Vim/Emacs modal editing
- Multiple cursors
- Collaborative editing
- Autosave to the original document
- Integrated Git staging or commits
- Full search-and-replace UI
- Split-view editing

These capabilities should not be architecturally prohibited, but should not delay this feature.

## **2. Required repository reconnaissance**

Before modifying code, the agent must identify the existing implementations of:

- Document loading and navigation
- Markdown rendering and preview state
- Plain-text document rendering
- Application message/update dispatch
- Iced subscriptions and keyboard handling
- Document toolbar and contextual action zones
- Theme accent colors and transitions
- Filesystem watching and external-change notifications
- Existing unsaved-state or modal-dialog infrastructure
- Platform-specific shortcut handling
- Existing tests and manual testing documentation

The agent must record which modules are reused and which new modules are necessary.

Do not introduce a parallel document manager or duplicate the application's existing file-loading logic.

### **Architectural constraint**

The existing preview pipeline remains authoritative for rendering Markdown. Edit mode supplies a different content source to that pipeline, not a second independent Markdown renderer.

## **3. Document state architecture**

Editing must be modeled independently from presentation.

Recommended logical structure:

```
Application
└── DocumentManager
    └── DocumentSession
        ├── DocumentIdentity
        ├── DiskSnapshot
        ├── EditSession
        │   ├── TextBuffer
        │   ├── Undo/Redo History
        │   ├── Cursor and Selection
        │   └── Editor Widget State
        ├── PersistenceState
        └── RenderState
```

The actual module boundaries should follow the repository's established architecture.

### **3.1 Proposed Rust types**

These are reference types, not a requirement to replace existing equivalents.

```
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentMode {
    Preview,
    Edit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Markdown,
    PlainText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStatus {
    Idle,
    Saving,
    Failed,
    Conflict,
}

#[derive(Debug, Clone)]
pub struct DiskRevision {
    pub content_hash: [u8; 32],
    pub byte_len: u64,
}

#[derive(Debug, Clone)]
pub struct DiskSnapshot {
    pub revision: DiskRevision,
    pub encoding: TextEncoding,
    pub line_endings: LineEnding,
    pub original_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf8Bom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
    Mixed,
    None,
}

#[derive(Debug)]
pub struct DocumentSession {
    pub path: PathBuf,
    pub kind: DocumentKind,
    pub mode: DocumentMode,
    pub disk: DiskSnapshot,
    pub edit: EditSession,
    pub save_status: SaveStatus,
    pub revision: u64,
}
```

`EditSession` should wrap the actual editor buffer and editor history.

Do not create a second mutable `String` that duplicates the text editor's authoritative content unless the implementation requires it.

### **3.2 Buffer representation**

Start by evaluating `iced::widget::text_editor`.

The agent must verify the installed Iced version and its actual API before choosing how to store editor content.

The preferred design is:

```
pub struct EditSession {
    pub content: iced::widget::text_editor::Content,
    pub saved_text: String,
    pub dirty: bool,
    pub content_revision: u64,
}
```

This is illustrative. If the editor's content type already provides reliable undo/redo history and cursor state, use those facilities rather than implementing redundant stacks.

For large files, avoid repeatedly materializing the entire editor content after every keystroke merely to compute dirty state. Use revision tracking for immediate UI updates and compare content with the saved snapshot at appropriate boundaries.

**Important:** A revision counter alone cannot determine whether a document is clean. Undoing all changes may restore the original content. Dirty state must ultimately reflect content equality with the saved version.

### **3.3 Document identity**

If the application already supports multiple opened files, document identity must be stable across navigation.

Prefer a repository-native document ID rather than relying solely on path strings.

Every asynchronous operation must carry the relevant document identity and revision to prevent a result from being applied to the wrong document.

## **4. State transitions**

Document lifecycle

Mode and dirty state are separate dimensions. Saving does not inherently change the current mode.

| Event                 | Expected behavior                                    |
| --------------------- | ---------------------------------------------------- |
| Enter edit            | Activate editor and restore editing selection        |
| Modify content        | Update working buffer and dirty state                |
| Escape                | Return to preview, retaining buffer                  |
| Re-enter edit         | Restore buffer, cursor, selection, and undo history  |
| Save                  | Persist current buffer, then update disk snapshot    |
| Undo to saved content | Clear dirty indicator                                |
| Close dirty document  | Request Save / Discard / Cancel                      |
| External modification | Detect revision mismatch and preserve working buffer |

### **4.1 Preview after editing**

When returning to preview with unsaved changes, the preview must render the current working buffer, not the stale disk content.

The application must make this distinction clear with a dirty indicator.

This allows the user to inspect Markdown formatting before saving.

## **5. Iced event architecture**

Use the application's existing `Message` and `update` pattern.

Suggested message variants:

```
pub enum Message {
    EnterEditMode,
    ExitEditMode,

    EditorAction(
        iced::widget::text_editor::Action
    ),

    SaveDocument,
    SaveCompleted {
        document_id: DocumentId,
        operation_id: u64,
        saved_revision: u64,
        result: Result<SaveOutcome, SaveError>,
    },

    ExternalDocumentChanged {
        document_id: DocumentId,
        revision: DiskRevision,
    },

    RequestCloseDocument(DocumentId),
    ResolveUnsavedChanges(UnsavedDecision),

    // Existing application messages...
}

pub enum UnsavedDecision {
    Save,
    Discard,
    Cancel,
}
```

`DocumentId`, `SaveOutcome`, and `SaveError` should use existing repository types when available.

### **5.1 Update behavior**

The update handler must enforce the following rules:

- Ignore editor actions unless the corresponding document is in edit mode.
- Never block the UI thread on disk writes.
- Keep text input independent from Markdown rendering.
- Apply save completions only to their originating document and operation.
- Prevent duplicate concurrent saves for the same document.
- Preserve a newer working buffer if editing continues during an asynchronous save.

### **5.2 Save while typing**

A subtle but important concurrency case:

1. Buffer is at revision 12.
2. User presses Save.
3. Save operation captures revision 12.
4. User types more, producing revision 13.
5. Save for revision 12 completes.

The disk now contains revision 12, but the editor contains revision 13.

The application must update the saved snapshot to revision 12 and keep the document dirty.

It must not incorrectly mark revision 13 as saved.

A save operation should therefore capture an immutable snapshot of the buffer and its revision.

### **5.3 Event ownership**

Keyboard shortcuts should be handled at the appropriate focus level.

The global keyboard subscription must not consume events intended for the editor.

For example, `Enter` should activate edit mode only when the preview viewport owns focus. It must not activate editing while a search input, dialog, file tree, or toolbar control is focused.

## **6. Focus and keyboard interaction**

### **6.1 Focus transitions**

**Entering edit mode**

1. Preserve preview scroll position.
2. Switch the viewport to the source editor.
3. Request focus on the editor.
4. Restore the previous editor cursor/selection if available.
5. Otherwise position the cursor at the beginning of the document.

**Exiting edit mode**

1. Preserve editor cursor and selection.
2. Preserve editor scroll position.
3. Switch to rendered preview.
4. Restore focus to the preview viewport.
5. Keep the working buffer intact.

The implementation must ensure that `Esc` is processed once. It must not both exit edit mode and trigger an unrelated application-level Escape action.

### **6.2 Keyboard map**

| Action          | macOS       | Linux / Windows |
| --------------- | ----------- | --------------- |
| Enter edit mode | Enter       | Enter           |
| Exit edit mode  | Esc         | Esc             |
| Save            | Cmd+S       | Ctrl+S          |
| Undo            | Cmd+Z       | Ctrl+Z          |
| Redo            | Cmd+Shift+Z | Ctrl+Shift+Z    |
| Select all      | Cmd+A       | Ctrl+A          |
| Copy            | Cmd+C       | Ctrl+C          |
| Cut             | Cmd+X       | Ctrl+X          |
| Paste           | Cmd+V       | Ctrl+V          |
| Find            | Cmd+F       | Ctrl+F          |

Additional requirements:

- Arrow keys move the caret normally.
- Shift extends selections.
- Home/End and word navigation follow platform conventions.
- Enter inserts a newline in edit mode.
- Tab inserts indentation in edit mode.
- Shift+Tab outdents when supported.
- IME input and composed Unicode characters must work correctly.
- Undo must group normal typing sensibly, not necessarily one history entry per character.

If the Iced editor cannot provide a required behavior, document the limitation and implement the smallest compatible extension rather than replacing the editor prematurely.

### **6.3 Tab accessibility**

Because Tab is used for indentation inside the editor, provide a reliable way to return keyboard focus to the surrounding application.

For v1, `Esc` is the primary mechanism. The editor must not trap keyboard-only users in a state they cannot exit.

## **7. Contextual toolbar and visual behavior**

The application should reuse its existing toolbar/action-zone component.

### **Preview mode**

Show the existing Edit action.

Save and Undo should not appear unless the application already has a deliberate convention for showing pending document actions in preview mode.

When previewing a dirty buffer, the toolbar or status area must still provide an accessible Save action.

### **Edit mode**

Display:

- Active Edit control
- Save control
- Undo control
- Redo control, if the action zone supports it without crowding

Recommended icon semantics:

| Control | Icon     | Behavior                    |
| ------- | -------- | --------------------------- |
| Edit    | `pencil` | Toggle editing              |
| Save    | `save`   | Persist buffer              |
| Undo    | `undo-2` | Undo last editing operation |
| Redo    | `redo-2` | Redo last undone operation  |

Disabled actions must be visually distinct and semantically disabled.

Tooltips should include platform-specific shortcuts.

### **7.1 Accent border**

When edit mode becomes active:

- Animate an accent-colored border around the document viewport.
- Use approximately 2px visual thickness.
- Transition over approximately 150ms.
- Avoid layout shifts.
- Highlight the Edit control with the same accent family.
- Respect reduced-motion preferences.

The border should wrap the document editing surface, not the entire application window.

The transition must not trigger Markdown reparsing or expensive layout reconstruction on every animation frame.

### **7.2 Status indicators**

Recommended status labels:

| Condition         | Label                   |
| ----------------- | ----------------------- |
| Preview, clean    | Preview                 |
| Editing, clean    | Editing                 |
| Editing, dirty    | Editing · Unsaved       |
| Preview, dirty    | Preview · Unsaved       |
| Saving            | Saving…                 |
| Save failed       | Save failed             |
| External conflict | File changed externally |

Use icons and text together where appropriate. Do not rely on color alone to communicate state.

## **8. Persistence and filesystem safety**

Persistence must be explicit and transactional to the extent supported by the target filesystem.

### **8.1 Save pipeline**

```
Save requested
    |
    v
Capture immutable buffer snapshot
    |
    v
Validate target file and disk revision
    |
    +---- mismatch ---> Conflict UI
    |
    v
Encode content
    |
    v
Create temporary file in target directory
    |
    v
Write all bytes
    |
    v
Flush and sync temporary file
    |
    v
Preserve applicable metadata
    |
    v
Replace original using supported atomic strategy
    |
    v
Sync parent directory where supported
    |
    v
Update saved snapshot and state
```

### **8.2 Encoding and line endings**

The application must preserve:

- UTF-8 without BOM
- UTF-8 with BOM
- LF
- CRLF
- Existing mixed line endings where practical
- Final newline presence or absence

For mixed line endings, a naive global conversion is unacceptable. The agent must either implement a preservation strategy or explicitly document a safe normalization policy before shipping.

Unsupported or invalid text encodings must not be silently rewritten as UTF-8.

### **8.3 File replacement details**

Temporary files should be created in the same directory as the original to maximize the possibility of atomic replacement.

Use a platform-appropriate replacement operation.

Account for:

- Windows sharing and replacement semantics
- Unix file permissions
- Symlinks
- Read-only files
- File ownership and metadata
- Failed writes
- Disk-full conditions
- Interrupted save operations

Atomic rename does not guarantee identical behavior on every filesystem.

**Symlink policy:** Do not silently replace a symlink with a regular file. Resolve and validate the target or reject the save with a clear error.

**Hard-link policy:** Replacing a pathname atomically can break hard-link relationships. Document this behavior or implement a deliberate policy.

A safe implementation should prioritize data preservation over attempting to handle every unusual filesystem configuration automatically.

### **8.4 External changes**

Before saving, compare the current disk revision with the snapshot from which the working buffer originated.

Use a content hash or equivalent reliable revision mechanism, not modification timestamps alone.

If the disk has changed, do not overwrite it automatically.

Offer:

- Review external changes
- Reload from disk, with confirmation if the working buffer is dirty
- Save As to a new file
- Explicit overwrite after warning and revalidation

A basic conflict dialog is sufficient for v1. A three-way merge editor is not required.

## **9. Undo and redo**

Undo and redo must operate on the editing session, not on the saved file.

Requirements:

- History survives exiting and re-entering edit mode.
- Saving does not automatically clear history.
- Undo after saving can make the document dirty again.
- Redo availability is cleared when a new divergent edit is made.
- Selection replacement, paste, indentation, and deletion participate in history.
- Undo/redo must restore cursor and selection sensibly.

Prefer the editor widget's native history model when it satisfies these requirements.

If a custom history implementation is necessary, use edit operations rather than full-document snapshots for each keystroke.

### **Memory considerations**

For large documents, avoid unlimited undo history.

A reasonable first implementation may use bounded history by memory usage or operation count, provided normal editing sessions are not unexpectedly truncated.

## **10. Rendering and performance**

The application must not reparse Markdown synchronously on every text input event.

### **10.1 Rendering strategy**

While in edit mode, display source text only.

When leaving edit mode:

1. Capture the current buffer revision.
2. Request Markdown rendering if necessary.
3. Reuse cached output when content is unchanged.
4. Ignore stale rendering results.
5. Display the updated preview.

For `.txt` documents, use the application's existing plain-text renderer.

### **10.2 Performance targets**

# **≤16ms**

Target input-to-paint at 60Hz

# **<100ms**

Typical mode transition

# **1–20MB**

Performance test range

# **0**

Disk writes while typing

These are performance objectives that must be measured in release builds, not assumed.

### **10.3 Benchmark scenarios**

Benchmark at least:

- 10KB Markdown document
- 100KB Markdown document
- 1MB Markdown document
- 5MB Markdown document
- 20MB plain-text document

Measure:

- Time to enter edit mode
- Keystroke latency
- Cursor movement responsiveness
- Selection performance
- Undo/redo latency
- Time to return to preview
- Peak memory usage

If `iced::widget::text_editor` proves unsuitable for large documents, record benchmark evidence before introducing a rope-backed editing implementation.

Do not optimize speculatively.

## **11. Testing requirements**

### **11.1 Unit tests**

Implement tests for:

- Mode transitions
- Dirty-state calculations
- Undo returning content to the saved state
- Save snapshot revision handling
- Save completion after subsequent edits
- Encoding and line-ending preservation
- External modification detection
- Save failures
- Stale asynchronous results
- Document identity isolation

### **11.2 Integration tests**

Test with temporary files and directories.

| Scenario                            | Expected result                  |
| ----------------------------------- | -------------------------------- |
| Edit without saving                 | Disk bytes unchanged             |
| Edit then save                      | Disk contains edited content     |
| Edit, Esc, re-enter                 | Buffer and history preserved     |
| Edit, Esc, close                    | Unsaved confirmation             |
| Save then undo                      | Document becomes dirty           |
| External file modified              | Conflict detected                |
| Save to read-only target            | Error, buffer retained           |
| Disk write fails                    | Original remains intact          |
| CRLF document edited                | Correct line-ending preservation |
| UTF-8 BOM document edited           | BOM preserved                    |
| Two documents edited                | Buffers remain isolated          |
| Save completes after further typing | Newer edits remain dirty         |

### **11.3 Manual platform tests**

Update `docs/MANUAL_TEST.md` or the repository's equivalent.

Verify on:

- macOS
- Linux X11
- Linux Wayland
- Windows, if currently supported

Pay particular attention to keyboard focus, text selection, IME behavior, window switching, clipboard operations, and native shortcut conventions.

## **12. Implementation milestones**

**Milestone 1: Architecture and feasibility**

Inspect the repository and installed Iced version. Identify editor capabilities, document state ownership, existing toolbar structure, and filesystem watcher behavior.

**Deliverable:** Short implementation note and confirmed module plan.

**Milestone 2: Editing foundation**

Implement source editor activation, in-memory buffer, mode transitions, dirty state, and preview rendering from the working buffer.

**Deliverable:** Functional editing without persistence.

**Milestone 3: Interaction and UI**

Implement keyboard shortcuts, focus transitions, contextual controls, active edit styling, animated border, and status indicators.

**Deliverable:** Complete interactive editing experience.

**Milestone 4: Persistence and recovery**

Implement explicit saving, snapshot revision tracking, external conflict detection, safe file replacement, unsaved-change dialogs, and error recovery.

**Deliverable:** Production-safe document persistence.

**Milestone 5: Testing and performance**

Complete automated tests, benchmark representative documents, verify platform behavior, and update manual testing documentation.

**Deliverable:** Verified feature ready for review and merge.

Each milestone should be implemented in reviewable commits. Avoid combining large architectural refactors with the initial editing implementation unless required.

## **13. Definition of done**

- Markdown and text files support source editing.
- Preview is replaced by the source editor in edit mode.
- Enter activates editing only when the preview has focus.
- Escape exits editing without discarding changes.
- Editing never modifies the original before Save.
- Save, Undo, and Redo behave correctly.
- Edit mode uses the theme accent border and highlighted Edit control.
- Unsaved changes survive mode transitions.
- Preview renders the current working buffer.
- Platform keyboard shortcuts are verified.
- Save failures preserve the working buffer.
- External modifications cannot silently overwrite user changes.
- Encoding and line endings are preserved according to the documented policy.
- Filesystem watcher interactions are safe.
- Performance benchmarks are recorded.
- Automated and manual tests pass.
- No regressions to document viewing or navigation.

## **14. Agent execution instructions**

**Implementation handoff**

&#x20;Copy brief

Implement GitHub issue #84 using this specification as the acceptance contract.

Begin with repository reconnaissance. Reuse existing application architecture, introduce the smallest necessary abstractions, and complete milestones sequentially.

Do not treat UI functionality alone as completion. Persistence safety, focus behavior, external-change handling, and performance are required parts of this feature.

At completion, report the files changed, architectural decisions, test results, benchmark results, and any known limitations.

## **Final engineering recommendation**

The highest-risk parts of this feature are not the editor widget or accent border. They are **document state ownership, asynchronous save correctness, focus routing, and external file changes**.

I would require the agent to establish those contracts early, before polishing the UI. The implementation should keep the editor's authoritative buffer alive across mode transitions and make persistence an explicit, revision-aware operation.

That gives Markdown Preview a genuine editing capability while retaining the simplicity and speed that make it useful as a document viewer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [X] #1 An edit mode exists for .md and .txt files
- [X] #2 ESC exits edit mode
- [X] #3 Standard OS keybindings work while editing
<!-- AC:END -->
