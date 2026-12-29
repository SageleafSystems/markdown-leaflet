// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
#[cfg(not(target_os = "macos"))]
use crate::app::AppMenu;
use crate::domain::diagrams::DiagramPalette;
use crate::domain::document::{self, Document, DocumentError, SaveError};
use crate::domain::editors::EditorOption;
use crate::domain::print::Diagram;
use crate::domain::recent::RecentItem;
use crate::domain::selection::BlockId;
use crate::domain::tasks::TaskId;
use crate::domain::walk::ScanRules;
use crate::domain::workspace::{OpenError, OpenRequest, Workspace};
use crate::gutter::{GutterSide, LeftTab, RightTab};
use crate::ui::diagrams::DiagramMenu;
use crate::ui::images::{ImageMenu, ImageTarget, Loaded};
use crate::ui::selectable_text::SelectionEvent;
use iced::widget::{image, markdown};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// A document read and parsed off the UI thread. `Message` must be `Clone`, so the result sits
/// behind a shared slot that the handler takes it from once.
#[derive(Debug, Clone)]
pub(crate) struct LoadedDocument(Arc<Mutex<Option<Result<Document, DocumentError>>>>);

impl LoadedDocument {
    /// Reads and parses `path` on a blocking thread.
    pub(crate) async fn load(path: PathBuf) -> Self {
        let result = tokio::task::spawn_blocking({
            let path = path.clone();
            move || Document::open(path)
        })
        .await
        .unwrap_or_else(|error| {
            Err(DocumentError {
                path,
                source: std::io::Error::other(error),
            })
        });
        Self(Arc::new(Mutex::new(Some(result))))
    }

    pub(crate) fn take(&self) -> Option<Result<Document, DocumentError>> {
        self.0.lock().ok()?.take()
    }

    /// An already-resolved load, so a test can drive `document_loaded` without a runtime.
    #[cfg(test)]
    pub(crate) fn ready(result: Result<Document, DocumentError>) -> Self {
        Self(Arc::new(Mutex::new(Some(result))))
    }
}

/// A workspace opened off the interface thread: the scan and the document read can take long on a
/// big folder. Like [`LoadedDocument`], the result sits behind a shared slot because `Message` must
/// be `Clone`.
#[derive(Debug, Clone)]
pub(crate) struct LoadedWorkspace(Arc<Mutex<Option<Result<Workspace, OpenError>>>>);

impl LoadedWorkspace {
    /// Runs `request` on a blocking thread.
    pub(crate) async fn load(request: OpenRequest, rules: ScanRules) -> Self {
        let target = request.clone();
        let result = tokio::task::spawn_blocking(move || request.run(&rules))
            .await
            .unwrap_or_else(|error| {
                Err(OpenError::Unreadable(DocumentError {
                    path: PathBuf::from(target.label()),
                    source: std::io::Error::other(error),
                }))
            });
        Self::ready(result)
    }

    /// A result that is already in hand.
    pub(crate) fn ready(result: Result<Workspace, OpenError>) -> Self {
        Self(Arc::new(Mutex::new(Some(result))))
    }

    pub(crate) fn take(&self) -> Option<Result<Workspace, OpenError>> {
        self.0.lock().ok()?.take()
    }
}

/// A checkbox write finished (or failed) on a blocking thread. Like [`LoadedDocument`], the
/// result sits behind a shared slot because `Message` must be `Clone`.
#[derive(Debug, Clone)]
pub(crate) struct SavedDocument(Arc<Mutex<Option<Result<SystemTime, SaveError>>>>);

impl SavedDocument {
    /// Writes `raw` to `path` on a blocking thread (see `domain::document::save`).
    pub(crate) async fn save(
        path: PathBuf,
        raw: String,
        expected_mtime: Option<SystemTime>,
    ) -> Self {
        let result =
            tokio::task::spawn_blocking(move || document::save(&path, &raw, expected_mtime))
                .await
                .unwrap_or_else(|error| Err(SaveError::Io(std::io::Error::other(error))));
        Self::ready(result)
    }

    /// A result that is already in hand, for tests.
    pub(crate) fn ready(result: Result<SystemTime, SaveError>) -> Self {
        Self(Arc::new(Mutex::new(Some(result))))
    }

    pub(crate) fn take(&self) -> Option<Result<SystemTime, SaveError>> {
        self.0.lock().ok()?.take()
    }
}

/// A checkbox was clicked; `FindViewer` fires this instead of toggling anything itself.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TaskToggleEvent(pub(crate) TaskId);

/// What was right-clicked, which decides the entries of the context menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ContextTarget {
    Preview,
    /// A file row in the nav.
    NavFile(PathBuf),
    /// A folder row in the nav.
    NavFolder(PathBuf),
    /// Empty space in the nav, which acts on the open folder's root.
    NavBlank,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    OpenFileClicked,
    OpenFolderClicked,
    /// Opens a folder picker whose result becomes a new tab (STORY-018.03 AC#2) rather than
    /// replacing the active one, unlike `OpenFolderClicked` — sent by the folder tab strip's
    /// add button (STORY-018.04 AC#3).
    OpenFolderInNewTabClicked,
    OpenRecent(RecentItem),
    /// A user-initiated pick of a Recent entry (panel row, Enter, File menu, macOS native Recent
    /// menu): one in another tab's folder focuses that tab, any other opens a new tab
    /// (STORY-018.03 AC#4), unlike `OpenRecent`'s unprompted raw open (Finder, CLI, drop,
    /// pickers, Retry never warn — STORY-069 D6/F5).
    ActivateRecent(RecentItem),
    FileOpened(Option<PathBuf>),
    FolderOpened(Option<(PathBuf, crate::domain::walk::Scan)>),
    /// `OpenFolderInNewTabClicked`'s result (STORY-018.03 AC#2).
    FolderOpenedInNewTab(Option<(PathBuf, crate::domain::walk::Scan)>),
    /// A tab's own body was clicked in the folder tab strip (STORY-018.04): switches to it,
    /// same as `State::switch_tab` — never prompts, whichever tab is dirty.
    FocusTab(usize),
    /// A tab's own close button was clicked in the folder tab strip (STORY-018.04): closes that
    /// tab, active or not — unlike `MenuAction::CloseCurrent`, which only ever closes the active
    /// one.
    CloseTab(usize),
    /// The folder tab strip's scroll-into-view operation finished measuring whether the active
    /// tab is fully visible (STORY-018.04 AC#5) — `None` when it already is, parallel to
    /// `NavCursorLocated`/`RecentCursorLocated`.
    FolderTabCursorLocated(Option<f32>),
    /// A file or folder (or a zip, extracted first) was dragged onto the window.
    FileDropped(PathBuf),
    FolderPoll,
    /// The nav menu's "Show Text Files" row: list `.txt` files alongside Markdown, or stop.
    ToggleShowTextFiles,
    /// The nav menu's "Show Images" row (STORY-054): list image files alongside Markdown, or
    /// stop.
    ToggleShowImages,
    FolderScanned(PathBuf, Vec<PathBuf>, std::time::Duration),
    /// A folder or file finished opening in the background. The number identifies the request, so
    /// a slower earlier open cannot replace a newer one.
    WorkspaceOpened(u64, OpenRequest, LoadedWorkspace),
    FileSelected(PathBuf),
    /// A file row was double-clicked (issue #84): opens it for editing — in the built-in editor,
    /// or externally, following `Config::default_editor_choice`.
    FileDoubleClicked(PathBuf),
    /// A document requested by `FileSelected` finished loading; the number is its request.
    DocumentLoaded(u64, LoadedDocument),
    /// The open document was re-read after changing on disk.
    DocumentReloaded(LoadedDocument),
    NavCommit(u64, PathBuf),
    ToggleFolder(PathBuf),
    NavCursorLocated(Option<f32>),
    RecentCursorLocated(Option<f32>),
    SearchChanged(String),
    /// The search bar's scope toggle: file names/paths, or file contents (task #33).
    SearchScopeToggled,
    /// A debounced background content scan finished. The number identifies the request and the
    /// `String` is the query it answers, so a slower earlier scan cannot overwrite a newer one's
    /// results (`State::visible_matches` also checks the query, belt and suspenders).
    ContentSearchCompleted(u64, String, Vec<PathBuf>),
    /// Opens the excluded file/folder patterns dialog (issue #125).
    OpenExcludeDialog,
    /// The exclude-patterns dialog's "add a pattern" field changed.
    ExcludeInputChanged(String),
    /// Adds `MenuState::exclude_input` to `Config::exclude`, persists it, and rescans.
    AddExcludePattern,
    /// Adds a preset pattern (one of `domain::walk::COMMON_EXCLUDE_PRESETS`) directly, bypassing
    /// the input field — the dialog's quick-add chips.
    AddExcludePreset(String),
    /// Removes a pattern from `Config::exclude`, persists it, and rescans.
    RemoveExcludePattern(String),
    FindChanged(String),
    FindNext,
    FindPrevious,
    CloseFind,
    FindLocated(Option<f32>),
    JumpToHeading(usize),
    HeadingLocated(Option<f32>),
    LinkClicked(markdown::Uri),
    /// An image was right-clicked; its menu opens at the position.
    ContextImagePressed(ImageTarget),
    /// Open an image file with the system's default program.
    OpenImage(PathBuf),
    CopyImagePath(PathBuf),
    /// Copies a remote image's URL to the clipboard.
    CopyImageUrl(String),
    /// A right-click's "Copy Image" was chosen: the decoded bitmap, an image's own or a
    /// rendered diagram's, goes to the system clipboard (`domain::clipboard_image`) rather than
    /// `iced::clipboard`, which only carries text.
    CopyImage(image::Handle),
    /// `CopyImage`'s clipboard write finished, off the UI thread; `Err` surfaces as the error
    /// banner.
    ImageCopied(Result<(), String>),
    /// A local image finished decoding (or failed); the time identifies the file version it read.
    ImageLoaded(
        PathBuf,
        Option<std::time::SystemTime>,
        Result<Loaded, String>,
    ),
    /// A remote image finished fetching and decoding (or failed) (issue #30).
    RemoteImageLoaded(String, Result<Loaded, String>),
    /// The open document's remote images are allowed to load, for this session (issue #30).
    AllowRemoteImages,
    /// The global "load remote images automatically" setting was flipped (issue #30).
    ToggleLoadRemoteImages,
    /// A right-click's "Reload Image" was chosen, for this specific local or remote image.
    ReloadImage(ImageTarget),
    /// A right-click's "Reload All Images" was chosen: every image of the open document.
    ReloadAllImages,
    /// A nav-selected image finished decoding (or failed) for the dedicated preview pane
    /// (STORY-054); the path guards a stale result against a selection that moved on.
    ImagePreviewLoaded(PathBuf, Result<Loaded, String>),
    /// A nav row's thumbnail finished decoding (or failed) (STORY-054); the time guards a
    /// stale result against a file that changed since its decode began.
    ThumbnailLoaded(
        PathBuf,
        Option<std::time::SystemTime>,
        Result<Loaded, String>,
    ),
    /// A `mermaid` fence finished rendering and rasterizing (or failed) (STORY-056). The
    /// palette and scale echo what it was planned under, so a result superseded by a later
    /// theme/zoom/display-scale change before it completed is dropped. Boxed: `DiagramPalette`
    /// is 8 owned `String`s, and `Message` is cloned often (every `ContextEntry::Item` carries
    /// one) — boxing keeps this one large variant from inflating every other.
    DiagramRendered(
        String,
        Box<DiagramPalette>,
        f32,
        Result<image::Handle, String>,
    ),
    /// A diagram or its source view was right-clicked; its menu opens at the position.
    ContextDiagramPressed(DiagramMenu),
    /// A right-click's "Show Source"/"Show Diagram" was chosen for this fence (by source text).
    ToggleDiagramSource(String),
    /// A right-click's "Copy Source" was chosen for this fence.
    CopyDiagramSource(String),
    /// The diagrams of the document at this path are drawn and it can be printed (STORY-057).
    PrintDiagramsDrawn(PathBuf, HashMap<String, Diagram>),
    /// Back in the session history.
    HistoryBack,
    /// Forward in the session history.
    HistoryForward,
    /// The preview's scroll offset, read just before a navigation.
    ScrollRead(Option<f32>),
    /// The preview scrolled, resized, or its content changed height.
    PreviewScrolled(iced::widget::scrollable::Viewport),
    /// The reader pressed or dragged the minimap at this y, in its own pixels.
    MinimapSeek(f32),
    /// Item index, top and height of each rendered block, read for the minimap.
    BlocksMeasured(crate::ui::measure_blocks::Measurement),
    /// A debounced re-measure of the preview came due; the number is the latest request.
    MeasureDue(u64),
    ReloadPoll,
    /// A task-list checkbox was clicked.
    TaskToggled(TaskId),
    /// A checkbox write finished; the path identifies which document, so a save that outlasts
    /// a document switch is ignored instead of touching the wrong one.
    DocumentSaved(PathBuf, SavedDocument),
    /// A `.xit` status run was left-clicked: cycle it to its plugin's next status. The index is
    /// its position in the open document's `plugin::ParsedDocument::elements`.
    PluginStatusCycled(usize),
    /// A `.xit` status run was right-clicked: open a menu to set it to a specific status.
    PluginStatusMenuRequested(usize, crate::plugin::StatusKind, iced::Rectangle),
    /// A status was chosen from that menu.
    PluginStatusSet(usize, crate::plugin::StatusKind),
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers, bool),
    TogglePanel(GutterSide),
    ToggleReadingLayout,
    ToggleFullscreen,
    WindowModeRead(Option<(iced::window::Id, iced::window::Mode)>),
    SelectRightTab(RightTab),
    SelectLeftTab(LeftTab),
    OpenWith(EditorOption),
    CopySource,
    SelectionStarted(BlockId, usize),
    SelectionExtended(BlockId, usize),
    /// Shift+click: move the selection's head, keeping its anchor.
    SelectionExtendedTo(BlockId, usize),
    /// Double- or triple-click selected this byte range of one leaf.
    SelectionRange(BlockId, usize, usize),
    SelectionEnded,
    SelectionCleared,
    /// A press landed on blank space between or beside the text: clears any selection, and
    /// arms dragging so a drag that then crosses into text starts a fresh selection there,
    /// rather than requiring the press itself to land on text.
    SelectionPressedBlank,
    /// Signed pixels per frame to scroll while a drag holds the pointer near
    /// or past the preview's top or bottom edge; 0 stops.
    SelectionAutoScroll(f32),
    AutoScrollTick,
    CopySelection,
    SelectAll,
    FindSelection,
    CopyLink(markdown::Uri),
    /// A preview leaf was right-clicked over this link; the menu opens next.
    ContextLinkPressed(markdown::Uri),
    OpenContextMenu(ContextTarget, iced::Point),
    /// An entry of the open context menu was chosen, by index.
    ContextMenuPick(usize),
    DismissContextMenu,
    /// A press on the menu panel itself (a disabled row or padding): swallowed so the
    /// click-away layer underneath does not close the menu.
    ContextMenuInert,
    /// The combined Open button was right-clicked; the rectangle is the button's bounds.
    OpenFileOrFolderDropdown(iced::Rectangle),
    /// The toolbar's Theme button was right-clicked; the rectangle is the button's bounds.
    OpenThemeDropdown(iced::Rectangle),
    /// The toolbar's Font button was pressed; the rectangle is the button's bounds.
    OpenFontDropdown(iced::Rectangle),
    /// The document-actions button was right-clicked; the rectangle is the button's bounds.
    OpenDocumentActionsDropdown(iced::Rectangle),
    /// The Files tab was right-clicked; the rectangle is the tab's bounds.
    OpenNavLayoutDropdown(iced::Rectangle),
    /// Show the Files nav as a tree or a flat list (issue #123).
    SetNavLayout(crate::domain::folder::NavLayout),
    /// The nav's New button was pressed; the rectangle is the button's bounds.
    OpenNewDropdown(iced::Rectangle),
    /// Start naming a new Markdown file in this folder.
    NewMarkdownFile(PathBuf),
    /// Start naming a new folder (created with a blank Markdown file) in this folder.
    NewFolder(PathBuf),
    /// Start renaming this file or folder in place.
    RenameItem(PathBuf),
    /// Ask whether to move this file or folder to the Trash.
    DeleteItem(PathBuf),
    /// The delete dialog's confirm button.
    ConfirmDelete,
    CancelDelete,
    /// A nav row (file or folder) was pressed; recorded in case the pointer moves past the drag
    /// threshold before it is released (STORY-074).
    NavPressStarted(PathBuf, iced::Point),
    /// `NavState::press`'s pointer moved past the drag threshold: it becomes a drag.
    NavDragStarted,
    /// The folder (or the workspace root) now under the pointer during a drag, already filtered
    /// to a legal destination (`domain::create::is_valid_drop_target`), or `None` to clear the
    /// highlight — the pointer moved onto an invalid target, or off every target altogether.
    NavDragHover(Option<PathBuf>),
    /// The drag ended over a legal destination: the dragged path, where it landed, and whether
    /// the platform drag-copy modifier was held (copy) or not (move).
    NavDropped {
        source: PathBuf,
        destination: PathBuf,
        copy: bool,
    },
    /// The drag ended with no legal destination under the pointer (released outside the nav, on
    /// a file row, or on an invalid folder), or Escape was pressed mid-drag or mid-press.
    NavDragCancelled,
    /// A hover-expand poll tick (STORY-075): while a collapsed folder has been the drag's hover
    /// target long enough, expand it one level so the user can drill in without re-dragging.
    NavHoverExpandTick,
    /// The live keyboard modifiers changed, tracked so a drag's indicated move/copy action can
    /// flip the instant the drag-copy modifier is pressed or released, without waiting for the
    /// pointer to move (STORY-074).
    ModifiersChanged(iced::keyboard::Modifiers),
    /// The undo toast's action after a move: moves `moved_to` back into `original_parent`
    /// (STORY-074). Just another move — reversed.
    NavUndoMove {
        moved_to: PathBuf,
        original_parent: PathBuf,
    },
    /// The undo toast's action after a copy: trashes the copy that was created (STORY-074).
    NavUndoCopy {
        created: PathBuf,
    },
    /// Enter, or the toolbar Edit button: show the source editor instead of the preview.
    StartEdit,
    /// Esc, or the toolbar Edit button again: resolve dirty changes before preview.
    ExitEdit,
    /// A keystroke, selection change, or other edit inside the source editor.
    EditorAction(iced::widget::text_editor::Action),
    /// Ctrl/Cmd+S, or the toolbar Save button.
    SaveEdit,
    /// An edit-mode write finished; the path identifies which document like `DocumentSaved`,
    /// and the text is the exact snapshot that was written, so the handler can tell whether a
    /// newer edit has since moved ahead of it (issue #84 §5.2) without re-reading the buffer's
    /// current, possibly different text.
    EditSaved(PathBuf, String, SavedDocument),
    /// Ctrl/Cmd+Z, or the toolbar Undo button.
    UndoEdit,
    /// Ctrl/Cmd+Shift+Z, or the toolbar Redo button.
    RedoEdit,
    /// The discard-changes dialog's Discard button.
    ConfirmDiscardEdit,
    /// The discard-changes dialog's Cancel button.
    CancelDiscardEdit,
    /// A formatting-toolbar button while editing (issue #84 follow-up): wraps the selection, or
    /// prefixes the current line, with the chosen Markdown syntax.
    InsertMarkdown(crate::domain::edit::MarkdownInsert),
    /// The external-link dialog's "Always do this" checkbox.
    ExternalLinkAlways(bool),
    /// Open the linked file's folder as the workspace.
    ExternalLinkOpenFolder,
    /// Open the linked file alone, leaving the open folder as it is.
    ExternalLinkOpenDocument,
    /// Open the linked file in another editor.
    ExternalLinkOpenWith(EditorOption),
    CancelExternalLink,
    NewItemChanged(String),
    /// Enter: create the item and open it.
    NewItemSubmit,
    /// A press outside the field: create the item if its name is valid, else discard it.
    NewItemBlur,
    /// Escape or Cancel: discard the draft.
    NewItemCancel,
    NewItemHover(bool),
    /// Show this path in the system file manager.
    RevealInFileManager(PathBuf),
    /// Open this file in a new app window.
    OpenInNewWindow(PathBuf),
    /// Open this file with the system's default program.
    OpenExternally(PathBuf),
    CopyPath(PathBuf),
    /// Copy this path relative to the open folder, with a toast (issue #122).
    CopyRelativePath(PathBuf),
    /// The toolbar's Open With button was pressed; the rectangle is the button's bounds.
    OpenEditorDropdown(iced::Rectangle),
    /// A details-panel metric card was pressed anywhere on it: copies its "Label: value" pair
    /// and flashes its value toward the accent color. The label also keys the flash in
    /// `State::copy_flash`.
    CopyMetric(&'static str, String),
    /// Copies every metric in this shape, from the details panel's "Copy All" button; also
    /// becomes its new type indicator and default for the next press.
    CopyAllStats(crate::domain::stats::StatsFormat),
    /// The details panel's "Copy All" button was right-clicked; the rectangle is the button's
    /// bounds.
    OpenMetricsFormatDropdown(iced::Rectangle),
    ResizeDragStart(GutterSide, f32),
    WindowResized(iced::Size),
    SidebarDragged(f32),
    SidebarDragEnd,
    ResizeZoneEntered(GutterSide),
    ResizeZoneExited(GutterSide),
    AnimationTick,
    /// The toolbar search field gained or lost keyboard focus.
    SearchFocused(bool),
    /// Clear the toolbar search and keep keyboard focus in it (the × button, or Escape with text).
    SearchCleared,
    DismissError,
    /// Dismiss the toast with this id (issue #43).
    DismissNotification(u64),
    /// A click, drag, or copy inside a toast's read-only title or detail text (issue #126) —
    /// applied to that field's `text_editor::Content` unless it is an edit, which would mutate
    /// text the toast itself owns.
    ToastTextAction(
        u64,
        super::ToastTextField,
        iced::widget::text_editor::Action,
    ),
    /// Absorbed and does nothing — used to stop a click from falling through a widget to
    /// whatever sits beneath it (the toast stack's own area, issue #126).
    Ignore,
    MenuAction(MenuAction),
    #[cfg(not(target_os = "macos"))]
    ToggleMenu(AppMenu),
    #[cfg(not(target_os = "macos"))]
    ActivateMenu(AppMenu),
    #[cfg(not(target_os = "macos"))]
    OpenRecentMenu,
    #[cfg(not(target_os = "macos"))]
    CloseRecentMenu,
    #[cfg(not(target_os = "macos"))]
    DismissMenu,
    DismissDialog,
    /// The OS asked to close the window (close button, Alt+F4, etc.) — must go through the
    /// same dirty-editing-session check as Quit, since `exit_on_close_request(false)` means
    /// nothing closes the app on its own (issue #115).
    WindowCloseRequested,
    #[cfg(target_os = "macos")]
    NativeMenuTick,

    /// The git footer's ellipsis/chevron was pressed; the rectangle is its bounds.
    OpenGitMenu(iced::Rectangle),
    /// Re-queries `domain::git::status` for the open workspace, off the UI thread.
    RefreshGitStatus,
    /// `domain::git::status`'s result for the workspace root it was asked about — discarded by
    /// the handler if that root is no longer the open workspace's (issue #77 §5).
    GitStatusLoaded(
        PathBuf,
        Result<Option<Box<crate::domain::git::GitWorkspaceStatus>>, String>,
    ),
    /// Starts `domain::git::diff` for the open document, off the UI thread (STORY-078).
    RefreshDiffView,
    /// `domain::git::diff`'s result for the path it was asked about -- discarded if that path
    /// is no longer the open document's, same staleness rule as `GitStatusLoaded`'s root.
    DiffLoaded(PathBuf, Result<String, String>),
    CopyGitBranchName,
    /// Opens the workspace root in a terminal (`Opener::open_in_terminal`).
    OpenGitTerminal,
    /// Opens the read-only dialog listing every changed file and its status.
    ShowGitChangedFiles,
    /// Opens `Dialog::GitCommit`, resetting its draft message and any previous inline error.
    /// Hidden from the git footer's menu for now (TASK-037) — not ready to ship — so this is
    /// only reachable from tests until it's wired back in.
    #[allow(dead_code)]
    ShowGitCommit,
    /// The commit message field changed.
    GitCommitMessageChanged(String),
    /// Runs `domain::git::commit` with the dialog's current message. A local op (no network), run
    /// synchronously like `stage_all`/`unstage_all`.
    CommitGit,
    /// Starts `domain::git::fetch`, off the UI thread.
    GitFetch,
    /// `fetch`'s result for the repo root it was asked about — discarded if that root is no
    /// longer the open workspace's, same staleness rule as `GitStatusLoaded`.
    GitFetchFinished(PathBuf, Result<(), String>),
    /// Starts `domain::git::pull_rebase`, off the UI thread.
    GitPullRebase,
    GitPullRebaseFinished(PathBuf, Result<(), String>),
    /// Starts `domain::git::push`, off the UI thread.
    GitPush,
    GitPushFinished(PathBuf, Result<(), String>),
    /// Runs `domain::git::stage_all` synchronously (a local op) and applies its returned status
    /// directly, no refresh round trip. Hidden from the git footer's menu for now (TASK-037).
    #[allow(dead_code)]
    GitStageAll,
    /// Runs `domain::git::unstage_all` synchronously, same as `GitStageAll`. Hidden from the git
    /// footer's menu for now (TASK-037).
    #[allow(dead_code)]
    GitUnstageAll,
    /// Opens the workspace root in the configured Git client (`Opener::open_in_git_client`).
    OpenGitClient,
}

impl From<markdown::Uri> for Message {
    fn from(uri: markdown::Uri) -> Self {
        Self::LinkClicked(uri)
    }
}

impl From<TaskToggleEvent> for Message {
    fn from(event: TaskToggleEvent) -> Self {
        Self::TaskToggled(event.0)
    }
}

impl From<ImageMenu> for Message {
    fn from(menu: ImageMenu) -> Self {
        Self::ContextImagePressed(menu.target)
    }
}

impl From<DiagramMenu> for Message {
    fn from(menu: DiagramMenu) -> Self {
        Self::ContextDiagramPressed(menu)
    }
}

impl From<crate::ui::images::LoadRemoteImages> for Message {
    fn from(_: crate::ui::images::LoadRemoteImages) -> Self {
        Self::AllowRemoteImages
    }
}

impl From<SelectionEvent> for Message {
    fn from(event: SelectionEvent) -> Self {
        match event {
            SelectionEvent::Start(block, offset) => Self::SelectionStarted(block, offset),
            SelectionEvent::Extend(block, offset) => Self::SelectionExtended(block, offset),
            SelectionEvent::ExtendTo(block, offset) => Self::SelectionExtendedTo(block, offset),
            SelectionEvent::Range(block, start, end) => Self::SelectionRange(block, start, end),
            SelectionEvent::End => Self::SelectionEnded,
            SelectionEvent::ContextLink(uri) => Self::ContextLinkPressed(uri),
        }
    }
}
