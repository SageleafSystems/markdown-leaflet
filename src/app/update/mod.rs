// SPDX-License-Identifier: GPL-3.0-or-later
//! The single decision point for user actions and timer messages: routes each
//! `Message` to the handler for its area.

use crate::app::{Message, State};
use crate::gutter::LeftTab;
use crate::ui::nav_scroll::RevealCursor;
use iced::Task;

mod context_menu;
mod delete;
mod diagrams;
mod dialog;
pub(crate) use dialog::Control;
mod edit;
mod exclude;
mod external_link;
mod files;
mod find;
mod focus;
mod git;
mod gutters;
mod history;
mod images;
mod keyboard;
pub(crate) use keyboard::copy_modifier_held;
mod layout;
mod menu;
mod minimap;
mod nav_drag;
mod navigation;
mod new_item;
mod notifications;
mod print;
mod selection;
mod tasks;
mod thumbnails;

impl State {
    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.dispatch(message);
        Task::batch([task, self.settle_sidebar()])
    }

    /// Keeps sidebar bookkeeping true however a view came or went: tab, toggle or resize.
    fn settle_sidebar(&mut self) -> Task<Message> {
        if !self.left_tab_visible(LeftTab::Recent) {
            self.nav.recent_hold = None;
        }
        if self.nav.reveal_in_files && self.left_tab_visible(LeftTab::Files) {
            self.nav.reveal_in_files = false;
            return iced::advanced::widget::operate(RevealCursor::new())
                .map(Message::NavCursorLocated);
        }
        Task::none()
    }

    fn dispatch(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuAction(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::ToggleMenu(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::ActivateMenu(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::OpenRecentMenu => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::CloseRecentMenu => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::DismissMenu => self.update_menu(message),
            Message::DismissDialog => self.update_menu(message),
            Message::WindowCloseRequested => self.update_menu(message),
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => self.update_menu(message),
            Message::OpenRecent(..) => self.update_files(message),
            Message::ActivateRecent(..) => self.update_files(message),
            Message::OpenFileClicked => self.update_files(message),
            Message::OpenFolderClicked => self.update_files(message),
            Message::OpenFolderInNewTabClicked => self.update_files(message),
            Message::FileOpened(..) => self.update_files(message),
            Message::FolderOpened(..) => self.update_files(message),
            Message::FolderOpenedInNewTab(..) => self.update_files(message),
            Message::FocusTab(..) => self.update_files(message),
            Message::CloseTab(..) => self.update_files(message),
            Message::FolderTabCursorLocated(..) => self.update_files(message),
            Message::FileDropped(..) => self.update_files(message),
            Message::FolderPoll | Message::ToggleShowTextFiles | Message::ToggleShowImages => {
                self.update_files(message)
            }
            Message::FolderScanned(..) | Message::WorkspaceOpened(..) => self.update_files(message),
            Message::FileSelected(..) => self.update_files(message),
            Message::FileDoubleClicked(..) => self.update_files(message),
            Message::DocumentLoaded(..) => self.update_files(message),
            Message::DocumentReloaded(..) => self.update_files(message),
            Message::NavCommit(..) => self.update_navigation(message),
            Message::ToggleFolder(..) | Message::SetNavLayout(..) => {
                self.update_navigation(message)
            }
            Message::NavCursorLocated(..) | Message::RecentCursorLocated(..) => {
                self.update_navigation(message)
            }
            Message::SearchChanged(..) => self.update_navigation(message),
            Message::SearchCleared => self.update_navigation(message),
            Message::SearchScopeToggled => self.update_navigation(message),
            Message::ContentSearchCompleted(..) => self.update_navigation(message),
            Message::OpenExcludeDialog
            | Message::ExcludeInputChanged(..)
            | Message::AddExcludePattern
            | Message::AddExcludePreset(..)
            | Message::RemoveExcludePattern(..) => self.update_exclude(message),
            Message::FindChanged(..) => self.update_find(message),
            Message::FindNext => self.update_find(message),
            Message::FindPrevious => self.update_find(message),
            Message::CloseFind => self.update_find(message),
            Message::FindLocated(..) => self.update_find(message),
            Message::JumpToHeading(..) => self.update_find(message),
            Message::HeadingLocated(..) => self.update_find(message),
            Message::LinkClicked(..) => self.update_files(message),
            Message::ImageLoaded(..) => self.update_images(message),
            Message::RemoteImageLoaded(..) => self.update_images(message),
            Message::AllowRemoteImages => self.update_images(message),
            Message::ToggleLoadRemoteImages => self.update_images(message),
            Message::OpenImage(..) => self.update_images(message),
            Message::CopyImagePath(..) => self.update_images(message),
            Message::CopyImageUrl(..) => self.update_images(message),
            Message::CopyImage(..) => self.update_images(message),
            Message::ImageCopied(..) => self.update_images(message),
            Message::ReloadImage(..) => self.update_images(message),
            Message::ReloadAllImages => self.update_images(message),
            Message::ImagePreviewLoaded(..) => self.update_images(message),
            Message::PrintDiagramsDrawn(path, drawn) => self.print_diagrams_drawn(&path, &drawn),
            Message::DiagramRendered(..) => self.update_diagrams(message),
            Message::ToggleDiagramSource(..) => self.update_diagrams(message),
            Message::CopyDiagramSource(..) => self.update_diagrams(message),
            Message::ThumbnailLoaded(..) => self.update_thumbnails(message),
            Message::ContextImagePressed(..) => self.update_context_menu(message),
            Message::ContextDiagramPressed(..) => self.update_context_menu(message),
            Message::HistoryBack => self.update_history(message),
            Message::HistoryForward => self.update_history(message),
            Message::ScrollRead(..) => self.update_history(message),
            Message::PreviewScrolled(..)
            | Message::BlocksMeasured(..)
            | Message::MeasureDue(..)
            | Message::MinimapSeek(..) => self.update_minimap(message),
            Message::ReloadPoll => self.update_files(message),
            Message::TaskToggled(..) => self.update_tasks(message),
            Message::DocumentSaved(..) => self.update_tasks(message),
            Message::PluginStatusCycled(..) => self.update_tasks(message),
            Message::PluginStatusSet(..) => self.update_tasks(message),
            Message::PluginStatusMenuRequested(..) => self.update_context_menu(message),
            Message::KeyPressed(..) => self.update_keyboard(message),
            Message::ModifiersChanged(..) => self.update_keyboard(message),
            Message::NavPressStarted(..)
            | Message::NavDragStarted
            | Message::NavDragHover(..)
            | Message::NavDropped { .. }
            | Message::NavDragCancelled
            | Message::NavHoverExpandTick
            | Message::NavUndoMove { .. }
            | Message::NavUndoCopy { .. } => self.update_nav_drag(message),
            Message::TogglePanel(..) => self.update_gutters(message),
            Message::SelectRightTab(..) => self.update_gutters(message),
            Message::SelectLeftTab(..) => self.update_gutters(message),
            Message::OpenWith(..) => self.update_files(message),
            Message::DismissError => self.update_files(message),
            Message::DismissNotification(..) | Message::ToastTextAction(..) => {
                self.update_notifications(message)
            }
            Message::Ignore => iced::Task::none(),
            Message::CopySource => self.update_files(message),
            Message::ResizeDragStart(..) => self.update_gutters(message),
            Message::SidebarDragged(..) => self.update_gutters(message),
            Message::SidebarDragEnd => self.update_gutters(message),
            Message::ResizeZoneEntered(..) => self.update_gutters(message),
            Message::ResizeZoneExited(..) => self.update_gutters(message),
            Message::AnimationTick => self.update_gutters(message),
            Message::SearchFocused(..) => self.update_gutters(message),
            Message::WindowResized(..) => self.update_layout(message),
            Message::ToggleReadingLayout
            | Message::ToggleFullscreen
            | Message::WindowModeRead(..) => self.update_layout(message),
            Message::SelectionStarted(..) => self.update_selection(message),
            Message::SelectionExtended(..) => self.update_selection(message),
            Message::SelectionEnded => self.update_selection(message),
            Message::SelectionCleared => self.update_selection(message),
            Message::SelectionPressedBlank => self.update_selection(message),
            Message::CopySelection => self.update_selection(message),
            Message::SelectAll => self.update_selection(message),
            Message::SelectionExtendedTo(..) => self.update_selection(message),
            Message::SelectionRange(..) => self.update_selection(message),
            Message::SelectionAutoScroll(..) => self.update_selection(message),
            Message::AutoScrollTick => self.update_selection(message),
            Message::FindSelection => self.update_selection(message),
            Message::CopyLink(..) => self.update_files(message),
            Message::ContextLinkPressed(..) => self.update_context_menu(message),
            Message::OpenContextMenu(..) => self.update_context_menu(message),
            Message::NewMarkdownFile(..)
            | Message::NewFolder(..)
            | Message::RenameItem(..)
            | Message::NewItemChanged(..)
            | Message::NewItemSubmit
            | Message::NewItemBlur
            | Message::NewItemCancel
            | Message::NewItemHover(..) => self.update_new_item(message),
            Message::DeleteItem(..) | Message::ConfirmDelete | Message::CancelDelete => {
                self.update_delete(message)
            }
            Message::StartEdit
            | Message::ExitEdit
            | Message::EditorAction(..)
            | Message::SaveEdit
            | Message::EditSaved(..)
            | Message::UndoEdit
            | Message::RedoEdit
            | Message::ConfirmDiscardEdit
            | Message::CancelDiscardEdit
            | Message::InsertMarkdown(..) => self.update_edit(message),
            Message::ExternalLinkAlways(..)
            | Message::ExternalLinkOpenFolder
            | Message::ExternalLinkOpenDocument
            | Message::ExternalLinkOpenWith(..)
            | Message::CancelExternalLink => self.update_external_link(message),
            Message::RevealInFileManager(..)
            | Message::OpenInNewWindow(..)
            | Message::OpenExternally(..)
            | Message::CopyPath(..)
            | Message::CopyRelativePath(..)
            | Message::CopyMetric(..)
            | Message::CopyAllStats(..) => self.update_files(message),
            Message::OpenNewDropdown(..)
            | Message::OpenNavLayoutDropdown(..)
            | Message::OpenDocumentActionsDropdown(..)
            | Message::OpenFileOrFolderDropdown(..)
            | Message::OpenFontDropdown(..)
            | Message::OpenThemeDropdown(..)
            | Message::OpenEditorDropdown(..)
            | Message::OpenGitMenu(..)
            | Message::OpenMetricsFormatDropdown(..) => self.update_context_menu(message),
            Message::ContextMenuPick(..) => self.update_context_menu(message),
            Message::DismissContextMenu | Message::ContextMenuInert => {
                self.update_context_menu(message)
            }
            Message::RefreshGitStatus
            | Message::GitStatusLoaded(..)
            | Message::RefreshDiffView
            | Message::DiffLoaded(..)
            | Message::CopyGitBranchName
            | Message::OpenGitTerminal
            | Message::ShowGitChangedFiles
            | Message::ShowGitCommit
            | Message::GitCommitMessageChanged(..)
            | Message::CommitGit
            | Message::GitFetch
            | Message::GitFetchFinished(..)
            | Message::GitPullRebase
            | Message::GitPullRebaseFinished(..)
            | Message::GitPush
            | Message::GitPushFinished(..)
            | Message::GitStageAll
            | Message::GitUnstageAll
            | Message::OpenGitClient => self.update_git(message),
        }
    }
}
