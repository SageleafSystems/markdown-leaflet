// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
#[cfg(not(target_os = "macos"))]
use crate::app::AppMenu;
use crate::domain::document::{Document, DocumentError};
use crate::domain::editors::EditorOption;
use crate::domain::recent::RecentItem;
use crate::domain::selection::BlockId;
use crate::gutter::{GutterSide, RightTab};
use crate::ui::images::{ImageMenu, Loaded};
use crate::ui::selectable_text::SelectionEvent;
use iced::widget::markdown;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OpenTarget {
    File,
    Folder,
    Recent(RecentItem),
}

#[cfg(target_os = "macos")]
impl std::fmt::Display for OpenTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::File => "Open File…",
            Self::Folder => "Open Folder…",
            Self::Recent(item) => return f.write_str(&item.compact_label()),
        })
    }
}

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
}

/// What was right-clicked, which decides the entries of the context menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextTarget {
    Preview,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    #[cfg(target_os = "macos")]
    OpenRequested(OpenTarget),
    OpenFileClicked,
    OpenFolderClicked,
    OpenRecent(RecentItem),
    FileOpened(Option<PathBuf>),
    FolderOpened(Option<(PathBuf, Vec<PathBuf>)>),
    FolderPoll,
    FolderScanned(PathBuf, Vec<PathBuf>),
    FileSelected(PathBuf),
    /// A document requested by `FileSelected` finished loading; the number is its request.
    DocumentLoaded(u64, LoadedDocument),
    /// The open document was re-read after changing on disk.
    DocumentReloaded(LoadedDocument),
    NavCommit(u64, PathBuf),
    ToggleFolder(PathBuf),
    SearchChanged(String),
    FindChanged(String),
    FindNext,
    FindPrevious,
    CloseFind,
    FindLocated(Option<f32>),
    JumpToHeading(usize),
    HeadingLocated(Option<f32>),
    LinkClicked(markdown::Uri),
    /// An image was right-clicked; its menu opens at the position.
    ContextImagePressed(PathBuf),
    /// Open an image file with the system's default program.
    OpenImage(PathBuf),
    CopyImagePath(PathBuf),
    /// A local image finished decoding (or failed); the time identifies the file version it read.
    ImageLoaded(
        PathBuf,
        Option<std::time::SystemTime>,
        Result<Loaded, String>,
    ),
    /// Back in the session history.
    HistoryBack,
    /// Forward in the session history.
    HistoryForward,
    /// The preview's scroll offset, read just before a navigation.
    ScrollRead(Option<f32>),
    ReloadPoll,
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers, bool),
    TogglePanel(GutterSide),
    SelectRightTab(RightTab),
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
    ResizeDragStart(GutterSide, f32),
    WindowResized(iced::Size),
    SidebarDragged(f32),
    SidebarDragEnd,
    ResizeZoneEntered(GutterSide),
    ResizeZoneExited(GutterSide),
    ResizeFadeTick,
    DismissError,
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
    #[cfg(target_os = "macos")]
    NativeMenuTick,
}

impl From<markdown::Uri> for Message {
    fn from(uri: markdown::Uri) -> Self {
        Self::LinkClicked(uri)
    }
}

impl From<ImageMenu> for Message {
    fn from(menu: ImageMenu) -> Self {
        Self::ContextImagePressed(menu.path)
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
