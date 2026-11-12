// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
#[cfg(not(target_os = "macos"))]
use crate::app::AppMenu;
use crate::domain::document::{Document, DocumentError};
use crate::domain::editors::EditorOption;
use crate::domain::recent::RecentItem;
use crate::gutter::{GutterSide, RightTab};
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
    ReloadPoll,
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers, bool),
    TogglePanel(GutterSide),
    SelectRightTab(RightTab),
    OpenWith(EditorOption),
    CopySource,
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
