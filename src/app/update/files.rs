// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening files and folders, rescans, reloads, and external programs.

use crate::app::message::LoadedDocument;
use crate::app::{ErrorNotice, FindState, Message, Mode, State};
use crate::domain::folder::expand_file_ancestors;
use crate::domain::links::{local_markdown_target, may_open_externally};
use crate::domain::recent::{RecentItem, RecentKind};
use crate::domain::walk::collect_markdown_files;
use crate::domain::workspace::{Workspace, include_selected};
use crate::platform::dialogs::{pick_file, pick_folder};
use iced::Task;

impl State {
    /// The Markdown file a clicked link names, when it lives in the open
    /// folder and should replace the current document instead of leaving
    /// the app.
    fn local_markdown_link(&self, uri: &str) -> Option<std::path::PathBuf> {
        let Mode::Folder { root, selected, .. } = &self.mode else {
            return None;
        };
        let doc_dir = selected.as_ref()?.path.parent()?;
        local_markdown_target(uri, doc_dir, root)
    }

    /// Whether a clicked link may go to the operating system. In single-file mode the document's
    /// own folder is the boundary for local links.
    fn may_open_link(&self, uri: &str) -> bool {
        let (doc_dir, root) = match &self.mode {
            Mode::Folder { root, selected, .. } => {
                let dir = selected
                    .as_ref()
                    .and_then(|s| s.path.parent())
                    .unwrap_or(root);
                (dir.to_path_buf(), root.clone())
            }
            _ => (std::path::PathBuf::new(), std::path::PathBuf::new()),
        };
        may_open_externally(uri, &doc_dir, &root)
    }

    pub(crate) fn update_files(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenRecent(item) => {
                match item.kind {
                    RecentKind::File => self.open_file(item.path),
                    RecentKind::Folder => self.open_folder(item.path, item.selected),
                }
                Task::none()
            }
            Message::OpenFileClicked => Task::perform(pick_file(), Message::FileOpened),
            Message::OpenFolderClicked => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Message::FileOpened(Some(path)) => {
                self.open_file(path);
                Task::none()
            }
            Message::FileOpened(None) => Task::none(),
            Message::FolderOpened(Some((root, files))) => {
                self.show_workspace(Workspace::new(root, files));
                Task::none()
            }
            Message::FolderOpened(None) => Task::none(),
            Message::FolderPoll => {
                if self.nav.scan_in_flight {
                    return Task::none();
                }
                let Mode::Folder { root, .. } = &self.mode else {
                    return Task::none();
                };
                let root = root.clone();
                let config = self.config.clone();
                self.nav.scan_in_flight = true;
                Task::perform(
                    async move {
                        let files = collect_markdown_files(&root, &config.scan_rules());
                        (root, files)
                    },
                    |(root, files)| Message::FolderScanned(root, files),
                )
            }
            Message::FolderScanned(scanned_root, scanned_files) => {
                self.nav.scan_in_flight = false;
                let Mode::Folder {
                    root,
                    files,
                    selected,
                    ..
                } = &mut self.mode
                else {
                    return Task::none();
                };
                if *root != scanned_root {
                    return Task::none();
                }
                if self
                    .nav
                    .draft
                    .as_ref()
                    .is_some_and(|draft| !draft.parent.is_dir())
                {
                    self.nav.draft = None;
                }
                if !scanned_root.is_dir() {
                    self.error = Some(ErrorNotice::new(
                        format!("Folder is unavailable: {}", scanned_root.display()),
                        Some(Message::OpenRecent(RecentItem {
                            kind: RecentKind::Folder,
                            path: scanned_root.clone(),
                            selected: None,
                        })),
                    ));
                    return Task::none();
                }
                let scanned_files = include_selected(
                    scanned_files,
                    selected.as_ref().map(|doc| doc.path.as_path()),
                );
                let removed_selection = selected
                    .as_ref()
                    .is_some_and(|doc| !scanned_files.contains(&doc.path));
                if removed_selection {
                    *selected = None;
                    self.find = FindState::default();
                    self.selection = None;
                    self.selecting = false;
                    self.leaves.clear();
                    self.error = Some(ErrorNotice::new(
                        "The selected file was removed from this folder. Choose another file from the sidebar.",
                        None,
                    ));
                }
                if *files != scanned_files {
                    *files = scanned_files;
                }
                if self
                    .nav
                    .cursor
                    .as_ref()
                    .is_some_and(|cursor| !cursor.exists())
                {
                    self.nav.cursor = None;
                    self.nav.invalidate_pending();
                }
                if removed_selection {
                    self.remember(RecentKind::Folder, scanned_root, None);
                }
                Task::none()
            }
            Message::FileSelected(path) => {
                self.nav.cursor = Some(path.clone());
                self.nav.invalidate_pending();
                if !matches!(self.mode, Mode::Folder { .. }) {
                    return Task::none();
                }
                self.nav.history_target = None;
                self.load_after_reading_scroll(path)
            }
            Message::DocumentLoaded(generation, loaded) => {
                if generation != self.nav.load_generation {
                    return Task::none();
                }
                let Some(result) = loaded.take() else {
                    return Task::none();
                };
                let mut recent_folder = None;
                let mut opened = None;
                let mut scroll = Task::none();
                let mut images = Task::none();
                let mut remeasure = Task::none();
                if let Mode::Folder { selected, .. } = &mut self.mode {
                    match result {
                        Ok(doc) => {
                            opened = Some(doc.path.clone());
                            *selected = Some(doc);
                            self.find = FindState::default();
                            self.error = None;
                            if let Mode::Folder { root, .. } = &self.mode {
                                recent_folder = Some(root.clone());
                            }
                            self.refresh_selection();
                            self.clear_minimap();
                            if let Some(path) = &opened {
                                scroll = self.finish_load(path.clone());
                            }
                            images = self.load_images();
                            remeasure = self.measure_preview_soon();
                        }
                        Err(err) => {
                            self.fail_load();
                            let path = err.path.clone();
                            self.error =
                                Some(ErrorNotice::new(err, Some(Message::FileSelected(path))))
                        }
                    }
                }
                if let (Some(root), Some(path)) = (recent_folder, opened) {
                    expand_file_ancestors(&root, &path, &mut self.nav.expanded);
                    self.remember(RecentKind::Folder, root, Some(path));
                }
                Task::batch([scroll, images, remeasure])
            }
            Message::LinkClicked(uri) => {
                if let Some(path) = self.local_markdown_link(&uri) {
                    return self.update(Message::FileSelected(path));
                }
                if !self.may_open_link(&uri) {
                    self.error = Some(ErrorNotice::new(
                        format!(
                            "Blocked link {uri}: only web, email and local document links open."
                        ),
                        None,
                    ));
                    return Task::none();
                }
                if let Err(err) = self.opener.open_link(&uri) {
                    self.error = Some(ErrorNotice::new(
                        format!("Couldn't open link {uri}: {err}"),
                        Some(Message::LinkClicked(uri)),
                    ));
                }
                Task::none()
            }
            Message::ReloadPoll => {
                if self.nav.reload_in_flight {
                    return Task::none();
                }
                let Mode::Folder {
                    selected: Some(doc),
                    ..
                } = &self.mode
                else {
                    return Task::none();
                };
                if !doc.is_stale() {
                    return Task::none();
                }
                self.nav.reload_in_flight = true;
                Task::perform(
                    LoadedDocument::load(doc.path.clone()),
                    Message::DocumentReloaded,
                )
            }
            Message::DocumentReloaded(loaded) => {
                self.nav.reload_in_flight = false;
                // An unreadable file is retried on the next tick, as when it was mid-write.
                let Some(Ok(reloaded)) = loaded.take() else {
                    return Task::none();
                };
                if let Mode::Folder {
                    selected: Some(doc),
                    ..
                } = &mut self.mode
                    && doc.path == reloaded.path
                {
                    *doc = reloaded;
                    self.refresh_find();
                    self.refresh_selection();
                }
                Task::batch([self.load_images(), self.measure_preview_soon()])
            }
            Message::OpenWith(editor) => {
                if let Some(doc) = self.current_document() {
                    if let Err(err) = self.opener.open_with(&doc.path, editor.command) {
                        self.error = Some(ErrorNotice::new(
                            format!(
                                "Couldn't open {} with {}: {err}",
                                doc.path.display(),
                                editor.name
                            ),
                            Some(Message::OpenWith(editor)),
                        ));
                    } else {
                        self.error = None;
                    }
                }
                Task::none()
            }
            Message::RevealInFileManager(path) => {
                let result = self.opener.reveal(&path);
                self.report_failure(
                    result,
                    "show",
                    &path,
                    Message::RevealInFileManager(path.clone()),
                )
            }
            Message::OpenInNewWindow(path) => {
                let result = self.opener.open_new_window(&path);
                self.report_failure(
                    result,
                    "open in a new window",
                    &path,
                    Message::OpenInNewWindow(path.clone()),
                )
            }
            Message::OpenExternally(path) => {
                let result = self.opener.open_link(&path.to_string_lossy());
                self.report_failure(result, "open", &path, Message::OpenExternally(path.clone()))
            }
            Message::CopyPath(path) => iced::clipboard::write(path.display().to_string()),
            Message::DismissError => {
                self.error = None;
                Task::none()
            }
            Message::CopyLink(uri) => iced::clipboard::write(uri),
            Message::CopySource => {
                if let Some(doc) = self.current_document() {
                    return iced::clipboard::write(doc.raw.clone());
                }
                Task::none()
            }
            _ => unreachable!("files messages are routed by State::update"),
        }
    }
}

impl State {
    /// Surfaces a failed OS hand-off as the error banner, with a retry.
    fn report_failure(
        &mut self,
        result: std::io::Result<()>,
        verb: &str,
        path: &std::path::Path,
        retry: Message,
    ) -> Task<Message> {
        if let Err(err) = result {
            self.error = Some(ErrorNotice::new(
                format!("Couldn't {verb} {}: {err}", path.display()),
                Some(retry),
            ));
        }
        Task::none()
    }
}
