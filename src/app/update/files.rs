// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening files and folders, rescans, reloads, and external programs.

use crate::app::{ErrorNotice, FindState, Message, Mode, State};
use crate::domain::document::Document;
use crate::domain::folder::expand_file_ancestors;
use crate::domain::recent::{RecentItem, RecentKind};
use crate::domain::walk::collect_markdown_files;
use crate::domain::workspace::{Workspace, include_selected};
use crate::platform::dialogs::{pick_file, pick_folder};
use iced::Task;

impl State {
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
                let mut recent_folder = None;
                if let Mode::Folder { selected, .. } = &mut self.mode {
                    match Document::open(path.clone()) {
                        Ok(doc) => {
                            *selected = Some(doc);
                            self.find = FindState::default();
                            self.error = None;
                            if let Mode::Folder { root, .. } = &self.mode {
                                recent_folder = Some(root.clone());
                            }
                        }
                        Err(err) => {
                            self.error = Some(ErrorNotice::new(
                                err,
                                Some(Message::FileSelected(path.clone())),
                            ))
                        }
                    }
                }
                if let Some(root) = recent_folder {
                    expand_file_ancestors(&root, &path, &mut self.nav.expanded);
                    self.remember(RecentKind::Folder, root, Some(path));
                }
                Task::none()
            }
            Message::LinkClicked(uri) => {
                if let Err(err) = self.opener.open_link(&uri) {
                    self.error = Some(ErrorNotice::new(
                        format!("Couldn't open link {uri}: {err}"),
                        Some(Message::LinkClicked(uri)),
                    ));
                }
                Task::none()
            }
            Message::ReloadPoll => {
                if let Mode::Folder {
                    selected: Some(doc),
                    ..
                } = &mut self.mode
                    && doc.reload_if_changed()
                {
                    self.refresh_find();
                }
                Task::none()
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
            Message::DismissError => {
                self.error = None;
                Task::none()
            }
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
