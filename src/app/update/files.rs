// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening files and folders, rescans, reloads, and external programs.

use crate::app::message::LoadedDocument;
use crate::app::{
    DocumentView, ErrorNotice, FindState, Message, Mode, PendingDiscard, State, ViewPolicy,
};
use crate::config::Config;
use crate::domain::document::DocumentKind;
use crate::domain::folder::expand_file_ancestors;
use crate::domain::links::{local_markdown_target, may_open_externally};
use crate::domain::recent::{self, RecentItem, RecentKind};
use crate::domain::walk::{collect_markdown_files, is_image_path};
use crate::domain::workspace::{OpenRequest, Workspace, include_selected};
use crate::gutter::LeftTab;
use crate::gutter::motion::{Easing, Tween};
use crate::platform::dialogs::{pick_file, pick_folder};
use crate::ui::nav_scroll::{FOLDER_TAB_CURSOR, FOLDER_TAB_SCROLL, RevealCursor};
use iced::Task;
use iced::widget::markdown;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long a metric card's value takes to fade from the accent color back to normal after a
/// copy.
const METRIC_FLASH_DURATION: Duration = Duration::from_millis(500);

/// A tween that starts at full accent color (1.0) and eases back to normal (0.0) right away:
/// a quick flash rather than a fade-in-then-out, so the copy reads as instant feedback.
fn metric_flash() -> Tween {
    Tween::new(1.0, 0.0, Instant::now(), METRIC_FLASH_DURATION, Easing::Out)
}

/// Whether `path` should preview as an image rather than open as a document (STORY-054): a
/// plugin claims first say over any extension, the same order `Document::open` uses.
fn previews_as_image(path: &std::path::Path) -> bool {
    crate::plugin::default_registry().resolve(path).is_none() && is_image_path(path)
}

impl State {
    pub(crate) fn open_workspace_guarded(
        &mut self,
        request: OpenRequest,
        view: ViewPolicy,
    ) -> Task<Message> {
        if let Some((index, selected)) = self.existing_tab_for(&request) {
            return self.focus_tab(index, selected);
        }
        if let Some(guard) =
            self.guard_dirty_action(PendingDiscard::OpenWorkspace(request.clone(), view))
        {
            return guard;
        }
        self.request_open(request, view)
    }

    /// A tab that already covers `request`'s target, if any (STORY-018.03 AC#3): the exact match
    /// for a folder (one nested inside an open tab's tree still gets its own, per `TabSet::add`'s
    /// rule), or the tab whose tree contains a file.
    fn existing_tab_for(&self, request: &OpenRequest) -> Option<(usize, Option<PathBuf>)> {
        match request {
            OpenRequest::Folder { root, selected } => self
                .tabs
                .index_of_root(root)
                .map(|index| (index, selected.clone())),
            OpenRequest::File(path) => self
                .tabs
                .find(path)
                .map(|index| (index, Some(path.clone()))),
            OpenRequest::Dropped(path) if path.is_dir() => {
                self.tabs.index_of_root(path).map(|index| (index, None))
            }
            OpenRequest::Dropped(path) => self
                .tabs
                .find(path)
                .map(|index| (index, Some(path.clone()))),
        }
    }

    /// Switches to `index` and selects `selected` inside it, if given (STORY-018.03 AC#3) -- no
    /// fresh scan or load, since the tab's state is already known, parked or active.
    fn focus_tab(&mut self, index: usize, selected: Option<PathBuf>) -> Task<Message> {
        let switch = self.switch_tab(index);
        let select = selected.map_or(Task::none(), |path| {
            self.update(Message::FileSelected(path))
        });
        Task::batch([switch, select])
    }

    /// A user-initiated pick of a Recent entry (STORY-069 D5/D6; STORY-018.03 AC#4): one already
    /// inside the open workspace stays there — a file is selected in place, a folder is revealed
    /// and selected in the tree. One in another tab's folder focuses that tab. Any other opens in
    /// a new tab, never a "switch workspace" prompt (STORY-018.03 removes that dialog — switching
    /// tabs never asks). None of it changes which sidebar view shows, or moves a row under the
    /// pointer (STORY-070).
    fn activate_recent(&mut self, item: RecentItem) -> Task<Message> {
        self.nav.recent_cursor = Some(item.path.clone());
        // Welcome shows the Recent list whatever the tab says, so the workspace it opens does
        // too. There is no open workspace to confirm leaving.
        let welcome = self.root().is_none();
        if welcome {
            self.gutters.left_tab = LeftTab::Recent;
        }
        if self.left_tab_visible(LeftTab::Recent) && self.nav.recent_hold.is_none() {
            self.nav.recent_hold = Some(self.recents.iter().map(|i| i.path.clone()).collect());
        }
        if welcome {
            return self.open_workspace_guarded(OpenRequest::from_recent(&item), ViewPolicy::Keep);
        }
        let here = self
            .root()
            .is_some_and(|root| recent::is_within(root, &item.path));
        if here {
            self.nav.reveal_in_files = true;
            return match item.kind {
                RecentKind::File => self.update(Message::FileSelected(item.path)),
                RecentKind::Folder => {
                    if let Mode::Folder { root, .. } = &self.mode {
                        expand_file_ancestors(root, &item.path, &mut self.nav.expanded);
                    }
                    self.nav.expanded.insert(item.path.clone());
                    self.select_folder(item.path)
                }
            };
        }
        let request = OpenRequest::from_recent(&item);
        if let Some((index, selected)) = self.existing_tab_for(&request) {
            return self.focus_tab(index, selected);
        }
        let OpenRequest::Folder { root, selected } = request else {
            unreachable!("OpenRequest::from_recent always yields Folder")
        };
        Task::batch([
            self.open_as_new_tab(root.clone()),
            self.request_open(OpenRequest::folder(root, selected), ViewPolicy::Keep),
        ])
    }

    /// Opens a folder in a new tab (STORY-018.03 AC#2): the picker result already carries a scan,
    /// so this skips `request_open`'s async round-trip, the same as `FolderOpened`'s own handler
    /// does for the "replace" path. Not wired into any menu or keyboard chord yet — that is
    /// STORY-018.05's "keyboard and menu commands" scope (doc-009's "Keyboard" section defers the
    /// chord decision there); driven directly here and from tests, same as STORY-018.02's
    /// `switch_tab`.
    fn folder_opened_in_new_tab(
        &mut self,
        root: PathBuf,
        scan: crate::domain::walk::Scan,
    ) -> Task<Message> {
        if let Some((index, selected)) =
            self.existing_tab_for(&OpenRequest::folder(root.clone(), None))
        {
            return self.focus_tab(index, selected);
        }
        Task::batch([
            self.open_as_new_tab(root.clone()),
            self.show_workspace(Workspace::from_scan(root, scan), ViewPolicy::ShowFiles),
        ])
    }

    /// The Markdown file a clicked link names, when it lives in the open
    /// folder and should replace the current document instead of leaving
    /// the app.
    fn local_markdown_link(&self, uri: &str) -> Option<std::path::PathBuf> {
        let Mode::Folder { root, selected, .. } = &self.mode else {
            return None;
        };
        let doc_dir = selected.as_ref()?.path.parent()?;
        local_markdown_target(uri, doc_dir, root, self.config.files.show_text)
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
            Mode::Welcome => (std::path::PathBuf::new(), std::path::PathBuf::new()),
        };
        may_open_externally(uri, &doc_dir, &root)
    }

    /// A background rescan finished: refresh the list, and drop a selection or folder that is gone.
    fn folder_scanned(
        &mut self,
        scanned_root: PathBuf,
        scanned_files: Vec<PathBuf>,
        took: std::time::Duration,
    ) -> Task<Message> {
        self.nav.scan_in_flight = false;
        self.nav.last_scan = took;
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
            tracing::warn!(
                context = "watcher",
                path = %scanned_root.display(),
                "folder is unavailable"
            );
            self.error = Some(ErrorNotice::new(
                format!("Folder is unavailable: {}", scanned_root.display()),
                Some(Message::OpenRecent(RecentItem::folder(
                    scanned_root.clone(),
                    None,
                ))),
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
        let files_changed = *files != scanned_files;
        let new_image_files: Vec<PathBuf> = if files_changed {
            scanned_files
                .iter()
                .filter(|path| is_image_path(path))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        if files_changed {
            tracing::debug!(context = "watcher", path = %scanned_root.display(), "folder contents changed externally");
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
        // The scan actually found something different, not just the same tree reported again on
        // this poll tick (TASK-041) -- e.g. another process committed, stashed, or switched
        // branches while this folder was open.
        if files_changed {
            Task::batch([
                self.maybe_refresh_git_status(),
                self.start_thumbnails(new_image_files),
            ])
        } else {
            Task::none()
        }
    }

    /// A document finished loading: show it, unless a newer open has superseded it.
    fn document_loaded(&mut self, generation: u64, loaded: LoadedDocument) -> Task<Message> {
        if generation != self.nav.load_generation {
            return Task::none();
        }
        self.nav.loading = false;
        let Some(result) = loaded.take() else {
            return Task::none();
        };
        // Taken unconditionally so a failed load, not just a successful one, clears it: it
        // must never carry over to a later, unrelated file (issue #84's double-click-to-edit).
        let start_edit = std::mem::take(&mut self.nav.edit_after_load);
        let previous_path = self.current_document().map(|doc| doc.path.clone());
        let mut recent_folder = None;
        let mut opened = None;
        let mut scroll = Task::none();
        let mut images = Task::none();
        let mut diagrams = Task::none();
        let mut remeasure = Task::none();
        let mut start_edit_task = Task::none();
        if let Mode::Folder { selected, .. } = &mut self.mode {
            match result {
                Ok(doc) => {
                    opened = Some(doc.path.clone());
                    // The diagram source/diagram toggle is ephemeral per open document (STORY-056):
                    // a reload of the same file keeps it, switching documents drops it.
                    if previous_path.as_ref() != opened.as_ref() {
                        self.diagrams_shown_as_source.clear();
                    }
                    // Plain text has no rendered form, so it is always shown as typed.
                    self.document_view = if doc.kind == DocumentKind::Text {
                        DocumentView::Source
                    } else {
                        DocumentView::Preview
                    };
                    *selected = Some(doc);
                    self.find = FindState::default();
                    self.error = None;
                    self.save_status = None;
                    self.nav.write_in_flight = false;
                    self.nav.write_dirty = false;
                    self.edit = None;
                    self.editing = false;
                    self.edit_border.snap_to(0.0);
                    if let Mode::Folder { root, .. } = &self.mode {
                        recent_folder = Some(root.clone());
                    }
                    self.refresh_selection();
                    self.clear_minimap();
                    if let Some(path) = &opened {
                        scroll = self.finish_load(path.clone());
                    }
                    images = self.load_images();
                    diagrams = self.load_diagrams();
                    remeasure = self.measure_preview_soon();
                    if start_edit {
                        start_edit_task = self.update(Message::StartEdit);
                    }
                }
                Err(err) => {
                    tracing::warn!(context = "render", path = %err.path.display(), error = %err, "couldn't open document");
                    self.fail_load();
                    let path = err.path.clone();
                    self.error = Some(ErrorNotice::new(err, Some(Message::FileSelected(path))));
                }
            }
        }
        let mut reveal = Task::none();
        if let (Some(root), Some(path)) = (recent_folder, opened) {
            expand_file_ancestors(&root, &path, &mut self.nav.expanded);
            self.remember(RecentKind::Folder, root.clone(), Some(path.clone()));
            // Selecting a file from the Files tree (or a link to one) only ever updated the
            // workspace's `Folder` entry above, never its own `File` entry, so Recent could not
            // list it separately (STORY-069 D1/F1).
            self.remember_file_in(path, root);
            // A no-op when the row was already visible (it usually was — the user just clicked
            // it); scrolls it into view when it was not, which an activation from Recent needs
            // (STORY-069 AC#6/#9).
            reveal =
                iced::advanced::widget::operate(RevealCursor::new()).map(Message::NavCursorLocated);
        }
        Task::batch([scroll, images, diagrams, remeasure, start_edit_task, reveal])
    }

    /// A file row was double-clicked (issue #84): hand it to the configured external editor, or
    /// open and start editing it in the built-in one. A dirty editing session elsewhere still
    /// gets its usual discard-changes guard through `FileSelected`; this just skips setting
    /// `edit_after_load` in that case, so the double-click's "also start editing" intent is
    /// simply dropped rather than firing on whatever the user navigates to next.
    fn file_double_clicked(&mut self, path: PathBuf) -> Task<Message> {
        if previews_as_image(&path) {
            // Nothing extra to do on a double-click: the image already opened in the preview
            // pane on the single click that selected it (STORY-054). "Edit on open" and a
            // configured external editor are both for text documents.
            return self.update(Message::FileSelected(path));
        }
        if let Some(editor) = self.config.default_editor_choice() {
            let (name, command) = (editor.name, editor.command);
            if let Err(err) = self.opener.open_with(&path, command) {
                self.error = Some(ErrorNotice::new(
                    format!("Couldn't open {} with {name}: {err}", path.display()),
                    Some(Message::FileDoubleClicked(path)),
                ));
            } else {
                self.error = None;
            }
            return Task::none();
        }
        if !self
            .edit
            .as_ref()
            .is_some_and(crate::domain::edit::EditSession::is_dirty)
        {
            self.nav.edit_after_load = true;
        }
        self.update(Message::FileSelected(path))
    }

    /// A link in the preview was clicked: open it here, ask about it, or hand it to the OS.
    fn link_clicked(&mut self, uri: markdown::Uri) -> Task<Message> {
        if let Some(path) = self.local_markdown_link(&uri) {
            return self.update(Message::FileSelected(path));
        }
        if let Some(path) = self.external_markdown_link(&uri) {
            return self.open_external_markdown(path);
        }
        if !self.may_open_link(&uri) {
            self.error = Some(ErrorNotice::new(
                format!("Blocked link {uri}: only web, email and local document links open."),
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

    /// Checks whether the shown document changed on disk and reloads it in the background.
    fn reload_poll(&mut self) -> Task<Message> {
        // Also skipped while an edit session is open (issue #84): an external change must never
        // silently clobber an open buffer, dirty or not — reloading a clean-but-open session
        // would still reset its undo history and cursor out from under the reader.
        if self.nav.reload_in_flight
            || self.nav.write_in_flight
            || self.editing
            || self.has_unsaved_edit()
        {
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

    /// What activating a tab (`State::switch_tab`/`open_as_new_tab`/`close_active_tab`) should
    /// kick off: the same three refresh triggers opening a workspace already starts
    /// (`show_workspace`) -- a rescan, a git-status refresh, and a reload if the open document
    /// changed on disk while the tab was parked -- plus the image/diagram caches
    /// `park_active_tab` dropped. Never overwrites unsaved edits: `reload_poll` already skips a
    /// dirty or mid-edit document.
    pub(crate) fn activate_tab(&mut self) -> Task<Message> {
        Task::batch([
            self.folder_poll(),
            self.refresh_git_status(),
            self.reload_poll(),
            self.load_images(),
            self.load_diagrams(),
            Self::reveal_active_tab(),
        ])
    }

    /// Scrolls the folder tab strip so the active tab is fully visible (STORY-018.04 AC#5): the
    /// same `RevealCursor` operation the file nav and Recent panel use to keep their own
    /// highlighted row in view, measured along the strip's horizontal axis instead. A no-op
    /// while the strip itself isn't shown (fewer than two tabs) -- there is nothing in the tree
    /// carrying `FOLDER_TAB_SCROLL`/`FOLDER_TAB_CURSOR` for the operation to find. No `self`
    /// parameter: it reads no part of `State`.
    fn reveal_active_tab() -> Task<Message> {
        iced::advanced::widget::operate(RevealCursor::for_ids_horizontal(
            FOLDER_TAB_SCROLL,
            FOLDER_TAB_CURSOR,
        ))
        .map(Message::FolderTabCursorLocated)
    }

    /// Starts a background rescan of the open folder unless one is already running.
    pub(crate) fn folder_poll(&mut self) -> Task<Message> {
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
                let started = std::time::Instant::now();
                let files = collect_markdown_files(&root, &config.scan_rules());
                (root, files, started.elapsed())
            },
            |(root, files, took)| Message::FolderScanned(root, files, took),
        )
    }

    /// A background reload finished: swap in the new contents if it is still the shown file.
    fn document_reloaded(&mut self, loaded: LoadedDocument) -> Task<Message> {
        self.nav.reload_in_flight = false;
        // An unreadable file is retried on the next tick, as when it was mid-write. Logged at
        // `debug`, not `warn`: at a 600ms poll interval a file mid-write for a few ticks would
        // otherwise flood the log with what is, by design, a transient and self-correcting
        // condition (issue #83 §3.3 "repeated identical warnings should be rate-limited").
        let loaded = loaded.take();
        if let Some(Err(error)) = &loaded {
            tracing::debug!(context = "fs", %error, "reload failed, will retry");
        }
        let Some(Ok(reloaded)) = loaded else {
            return Task::none();
        };
        let mut reloaded_current = false;
        if let Mode::Folder {
            selected: Some(doc),
            ..
        } = &mut self.mode
            && doc.path == reloaded.path
        {
            *doc = reloaded;
            self.refresh_find();
            self.refresh_selection();
            reloaded_current = true;
        }
        // The open document changed on disk out from under the app (TASK-041) -- e.g. the user
        // ran `git checkout`/`stash`/`pull` in a terminal while it was open.
        let git_refresh = if reloaded_current {
            self.maybe_refresh_git_status()
        } else {
            Task::none()
        };
        Task::batch([
            self.load_images(),
            self.load_diagrams(),
            self.measure_preview_soon(),
            git_refresh,
        ])
    }

    pub(crate) fn update_files(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenRecent(item) => {
                self.nav.recent_cursor = Some(item.path.clone());
                self.open_workspace_guarded(OpenRequest::from_recent(&item), ViewPolicy::ShowFiles)
            }
            Message::ActivateRecent(item) => self.activate_recent(item),
            Message::WorkspaceOpened(generation, request, loaded) => {
                // A newer open has started since; its result is the one to show.
                if generation == self.nav.open_generation
                    && let Some(result) = loaded.take()
                {
                    let view = self.nav.opening_view;
                    if let Some(guard) = self
                        .guard_dirty_action(PendingDiscard::OpenWorkspace(request.clone(), view))
                    {
                        return guard;
                    }
                    return self.finish_open(request, result);
                }
                Task::none()
            }
            Message::OpenFileClicked => Task::perform(pick_file(), Message::FileOpened),
            Message::OpenFolderClicked => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Message::OpenFolderInNewTabClicked => Task::perform(
                pick_folder(self.config.clone()),
                Message::FolderOpenedInNewTab,
            ),
            Message::FileOpened(Some(path)) => {
                self.open_workspace_guarded(OpenRequest::file(&path), ViewPolicy::ShowFiles)
            }
            Message::FileDropped(path) => {
                self.open_workspace_guarded(OpenRequest::dropped(path), ViewPolicy::ShowFiles)
            }
            Message::FileOpened(None)
            | Message::FolderOpened(None)
            | Message::FolderOpenedInNewTab(None)
            | Message::FolderTabCursorLocated(None) => Task::none(),
            Message::FolderOpened(Some((root, scan))) => {
                if let Some((index, selected)) =
                    self.existing_tab_for(&OpenRequest::folder(root.clone(), None))
                {
                    return self.focus_tab(index, selected);
                }
                if let Some(guard) = self.guard_dirty_action(PendingDiscard::OpenWorkspace(
                    OpenRequest::folder(root.clone(), None),
                    ViewPolicy::ShowFiles,
                )) {
                    return guard;
                }
                self.show_workspace(Workspace::from_scan(root, scan), ViewPolicy::ShowFiles)
            }
            Message::FolderOpenedInNewTab(Some((root, scan))) => {
                self.folder_opened_in_new_tab(root, scan)
            }
            Message::FocusTab(index) => self.switch_tab(index),
            Message::CloseTab(index) => self.close_tab(index),
            Message::FolderTabCursorLocated(Some(offset)) => iced::widget::operation::scroll_to(
                FOLDER_TAB_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: Some(offset),
                    y: None,
                },
            ),
            Message::FolderPoll => self.folder_poll(),
            Message::ToggleShowTextFiles => {
                let shown = !self.config.files.show_text;
                match Config::save_show_text(shown) {
                    Ok(()) => {
                        self.config.files.show_text = shown;
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(error, None));
                        return Task::none();
                    }
                }
                // Rescan now under the new rules; a scan already running used the old ones.
                self.nav.scan_in_flight = false;
                self.folder_poll()
            }
            Message::ToggleShowImages => {
                let shown = !self.config.files.show_images;
                match Config::save_show_images(shown) {
                    Ok(()) => {
                        self.config.files.show_images = shown;
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(error, None));
                        return Task::none();
                    }
                }
                // Rescan now under the new rules; a scan already running used the old ones.
                self.nav.scan_in_flight = false;
                self.folder_poll()
            }
            Message::FolderScanned(scanned_root, scanned_files, took) => {
                self.folder_scanned(scanned_root, scanned_files, took)
            }
            Message::FileSelected(path) => {
                if let Some(guard) =
                    self.guard_dirty_action(crate::app::PendingDiscard::OpenFile(path.clone()))
                {
                    return guard;
                }
                self.nav.cursor = Some(path.clone());
                self.nav.invalidate_pending();
                if !matches!(self.mode, Mode::Folder { .. }) {
                    return Task::none();
                }
                if previews_as_image(&path) {
                    return self.open_image_preview(path);
                }
                self.image_preview = None;
                self.nav.history_target = None;
                self.load_after_reading_scroll(path)
            }
            Message::FileDoubleClicked(path) => self.file_double_clicked(path),
            Message::DocumentLoaded(generation, loaded) => self.document_loaded(generation, loaded),
            Message::LinkClicked(uri) => self.link_clicked(uri),
            Message::ReloadPoll => self.reload_poll(),
            Message::DocumentReloaded(loaded) => self.document_reloaded(loaded),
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
            Message::CopyRelativePath(path) => {
                let relative = self.relative_path(&path);
                Task::batch([
                    iced::clipboard::write(relative),
                    self.notify_expiring(
                        crate::app::NotificationKind::Success,
                        "Copied relative path.",
                        crate::app::QUICK_TOAST_DURATION,
                    ),
                ])
            }
            Message::CopyMetric(label, value) => {
                self.copy_flash.insert(label, metric_flash());
                Task::batch([
                    iced::clipboard::write(format!("{label}: {value}")),
                    self.notify_expiring(
                        crate::app::NotificationKind::Success,
                        "Copied to clipboard.",
                        crate::app::QUICK_TOAST_DURATION,
                    ),
                ])
            }
            Message::CopyAllStats(format) => {
                self.menus.stats_format = format;
                match self.current_document() {
                    Some(doc) => Task::batch([
                        iced::clipboard::write(doc.stats.format(doc.outline.len(), format)),
                        self.notify_expiring(
                            crate::app::NotificationKind::Success,
                            "Copied to clipboard.",
                            crate::app::QUICK_TOAST_DURATION,
                        ),
                    ]),
                    None => Task::none(),
                }
            }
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
    pub(crate) fn report_failure(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Dialog, LoadedWorkspace};
    use crate::domain::document::Document;
    use crate::domain::walk::Scan;
    use crate::domain::workspace::OpenRequest;
    use crate::gutter::GutterSide;
    use iced::widget::text_editor::{Action, Edit, Motion};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    /// A folder with `a.md` and `b.md`, shown with `a.md` selected, open as tab 0.
    fn open_folder_state(name: &str) -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir(&format!("files-{name}"));
        std::fs::write(dir.join("a.md"), "# a").unwrap();
        std::fs::write(dir.join("b.md"), "# b").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md"), dir.join("b.md")],
            query: String::new(),
            selected: Document::open(dir.join("a.md")).ok(),
        };
        state.tabs.add(dir.to_path_buf());
        (state, dir)
    }

    fn files_of(state: &State) -> Vec<PathBuf> {
        match &state.mode {
            Mode::Folder { files, .. } => files.clone(),
            Mode::Welcome => Vec::new(),
        }
    }

    fn selected_of(state: &State) -> Option<PathBuf> {
        match &state.mode {
            Mode::Folder { selected, .. } => selected.as_ref().map(|doc| doc.path.clone()),
            Mode::Welcome => None,
        }
    }

    fn folder_item(path: &Path) -> RecentItem {
        RecentItem::folder(path.to_path_buf(), None)
    }

    fn make_dirty(state: &mut State) {
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Move(Motion::DocumentEnd)));
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
    }

    #[test]
    fn workspace_requests_wait_for_dirty_edit_resolution() {
        let (mut state, dir) = open_folder_state("dirty-open");
        let other = crate::testutil::scratch_dir("files-other-workspace");
        std::fs::write(other.join("other.md"), "# other").unwrap();
        make_dirty(&mut state);
        let original = selected_of(&state);

        let _ = state.update(Message::OpenRecent(folder_item(&other)));
        assert!(state.nav.opening.is_none());
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        let _ = state.update(Message::CancelDiscardEdit);
        assert_eq!(selected_of(&state), original);
        assert!(state.editing && state.edit.as_ref().unwrap().is_dirty());

        let _ = state.update(Message::FileOpened(Some(other.join("other.md"))));
        let _ = state.update(Message::FileDropped(other.to_path_buf()));
        let _ = state.update(Message::FolderOpened(Some((
            other.to_path_buf(),
            Scan {
                files: vec![other.join("other.md")],
                unreadable: vec![],
            },
        ))));
        // The first request is the one the dialog is asking about; later ones are dropped.
        let first = OpenRequest::file(&other.join("other.md"));
        assert!(matches!(
            state.nav.pending_discard,
            Some(crate::app::PendingDiscard::OpenWorkspace(ref request, _)) if *request == first
        ));
        assert_eq!(selected_of(&state), original);
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert_eq!(state.nav.opening, Some(first));
        state.complete_pending_open();
        let real = std::fs::canonicalize(other.join("other.md")).unwrap();
        assert_eq!(files_of(&state), vec![real]);
        assert!(state.nav.pending_discard.is_none());
        assert!(!state.editing);
        assert_eq!(std::fs::read_to_string(dir.join("a.md")).unwrap(), "# a");
    }

    #[test]
    fn saving_replays_the_requested_workspace_open_once() {
        let (mut state, dir) = open_folder_state("save-before-open");
        let other = crate::testutil::scratch_dir("save-open-target");
        std::fs::write(other.join("other.md"), "# other").unwrap();
        make_dirty(&mut state);
        let path = dir.join("a.md");
        let text = state.edit.as_ref().unwrap().text();
        let _ = state.update(Message::OpenRecent(folder_item(&other)));
        let _ = state.update(Message::SaveEdit);
        assert!(state.nav.opening.is_none());
        let _ = state.update(Message::EditSaved(
            path,
            text,
            crate::app::message::SavedDocument::ready(Ok(std::time::SystemTime::now())),
        ));
        let generation = state.nav.open_generation;
        assert_eq!(
            state.nav.opening,
            Some(OpenRequest::folder(other.to_path_buf(), None))
        );
        assert!(state.nav.pending_discard.is_none());
        state.complete_pending_open();
        assert_eq!(state.nav.open_generation, generation);
        let real = std::fs::canonicalize(other.join("other.md")).unwrap();
        assert_eq!(files_of(&state), vec![real]);
    }

    #[test]
    fn an_open_started_before_edit_cannot_replace_dirty_workspace() {
        let (mut state, dir) = open_folder_state("open-race");
        let other = crate::testutil::scratch_dir("files-race-target");
        std::fs::write(other.join("other.md"), "# other").unwrap();
        let request = OpenRequest::folder(other.to_path_buf(), None);
        let _ = state.update(Message::OpenRecent(folder_item(&other)));
        let generation = state.nav.open_generation;
        make_dirty(&mut state);
        let loaded = LoadedWorkspace::ready(request.run(&state.config.scan_rules()));
        let _ = state.update(Message::WorkspaceOpened(
            generation,
            request.clone(),
            loaded,
        ));
        assert_eq!(selected_of(&state), Some(dir.join("a.md")));
        assert!(state.nav.opening.is_none());
        assert!(matches!(
            state.nav.pending_discard,
            Some(crate::app::PendingDiscard::OpenWorkspace(..))
        ));
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert_eq!(state.nav.opening, Some(request));
    }

    #[test]
    fn selecting_a_file_flags_the_load_and_clears_it_once_loaded() {
        let (mut state, dir) = open_folder_state("loading-flag");
        let _ = state.update(Message::FileSelected(dir.join("b.md")));
        assert!(state.nav.loading, "a load is now in flight");
        let doc = Document::open(dir.join("b.md")).unwrap();
        let loaded = LoadedDocument::ready(Ok(doc));
        let _ = state.document_loaded(state.nav.load_generation, loaded);
        assert!(!state.nav.loading, "the completed load clears the flag");
    }

    #[test]
    fn opening_a_recent_folder_lists_its_files_with_nothing_selected() {
        let (_state, dir) = open_folder_state("recent-folder");
        let mut state = State::blank();
        let _ = state.update(Message::OpenRecent(folder_item(&dir)));
        state.complete_pending_open();
        assert_eq!(files_of(&state).len(), 2);
        assert_eq!(selected_of(&state), None);
        assert!(state.error.is_none());
    }

    #[test]
    fn opening_a_recent_file_selects_it_in_its_folder() {
        let (_state, dir) = open_folder_state("recent-file");
        let mut state = State::blank();
        let item = RecentItem::file(dir.join("b.md"), dir.to_path_buf());
        let _ = state.update(Message::OpenRecent(item));
        state.complete_pending_open();
        assert!(selected_of(&state).is_some_and(|path| path.ends_with("b.md")));
        assert_eq!(files_of(&state).len(), 2);
    }

    #[test]
    fn opening_a_missing_recent_folder_reports_it_with_a_retry() {
        let dir = crate::testutil::scratch_dir("files-missing");
        let mut state = State::blank();
        let _ = state.update(Message::OpenRecent(folder_item(&dir.join("gone"))));
        state.complete_pending_open();
        assert!(state.nav.opening.is_none(), "the progress text is cleared");
        assert!(
            matches!(state.mode, Mode::Welcome),
            "stays on the welcome screen"
        );
        let notice = state.error.as_ref().expect("an error notice");
        assert!(notice.retry.is_some());
    }

    #[test]
    fn a_picked_folder_opens_and_a_cancelled_pick_changes_nothing() {
        let (_state, dir) = open_folder_state("picked");
        let mut state = State::blank();
        let _ = state.update(Message::FolderOpened(None));
        assert!(matches!(state.mode, Mode::Welcome));
        let scan = Scan {
            files: vec![dir.join("a.md")],
            unreadable: vec![dir.join("locked")],
        };
        let _ = state.update(Message::FolderOpened(Some((dir.to_path_buf(), scan))));
        assert_eq!(files_of(&state), vec![dir.join("a.md")]);
        assert!(state.error.as_ref().unwrap().message.contains("“locked”"));
        let _ = state.update(Message::FileOpened(None));
        assert_eq!(
            files_of(&state).len(),
            1,
            "a cancelled file pick changes nothing"
        );
        assert_eq!(state.tabs.len(), 1, "a boot-like open gets its one tab");
    }

    /// STORY-018.03 AC#1: `OpenFolderClicked`, `OpenFileClicked`, a drop, Finder and the command
    /// line all replace the active tab's root rather than adding one.
    #[test]
    fn opening_a_different_folder_replaces_the_active_tab_instead_of_adding_one() {
        let (mut state, _dir) = open_folder_state("replace-active");
        let other = crate::testutil::scratch_dir("files-replace-active-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let _ = state.update(Message::FolderOpened(Some((
            other.to_path_buf(),
            Scan {
                files: vec![other.join("note.md")],
                unreadable: vec![],
            },
        ))));
        assert_eq!(state.tabs.len(), 1, "replaced, not added");
        assert_eq!(
            state.tabs.active_root().map(Path::to_path_buf),
            Some(other.to_path_buf())
        );
    }

    /// STORY-018.03 AC#2: a folder picked for a new tab is added alongside the active one, not
    /// in its place -- driven directly, same as STORY-018.02's `switch_tab` (no menu wiring yet,
    /// left for STORY-018.05).
    #[test]
    fn opening_a_folder_in_a_new_tab_adds_it_alongside_the_active_one() {
        let (mut state, dir) = open_folder_state("new-tab");
        let other = crate::testutil::scratch_dir("files-new-tab-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let _ = state.update(Message::FolderOpenedInNewTab(Some((
            other.to_path_buf(),
            Scan {
                files: vec![other.join("note.md")],
                unreadable: vec![],
            },
        ))));
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.tabs.active_index(), Some(1));
        assert_eq!(
            state.tabs.active_root().map(Path::to_path_buf),
            Some(other.to_path_buf())
        );
        let _ = state.switch_tab(0);
        match &state.mode {
            Mode::Folder { root, .. } => assert_eq!(root, &dir.to_path_buf()),
            Mode::Welcome => panic!("the first tab's folder should still be there, parked"),
        }
    }

    #[test]
    fn opening_a_folder_that_already_has_a_tab_focuses_it_instead_of_replacing_active() {
        let (mut state, dir) = open_folder_state("focus-folder");
        let other = crate::testutil::scratch_dir("files-focus-folder-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let _ = state.update(Message::FolderOpenedInNewTab(Some((
            other.to_path_buf(),
            Scan {
                files: vec![other.join("note.md")],
                unreadable: vec![],
            },
        ))));
        assert_eq!(state.tabs.len(), 2, "two tabs open, \"other\" active");

        // STORY-018.03 AC#3: opening `dir` again, now tab 0's folder, focuses tab 0 instead of
        // starting a fresh scan or adding a third tab.
        let _ = state.update(Message::FolderOpened(Some((
            dir.to_path_buf(),
            Scan {
                files: vec![dir.join("a.md"), dir.join("b.md")],
                unreadable: vec![],
            },
        ))));
        assert_eq!(state.tabs.len(), 2, "no third tab");
        assert_eq!(state.tabs.active_index(), Some(0));
        match &state.mode {
            Mode::Folder { root, .. } => assert_eq!(root, &dir.to_path_buf()),
            Mode::Welcome => panic!("expected the first tab's folder"),
        }
    }

    #[test]
    fn opening_a_file_inside_another_tabs_folder_focuses_that_tab_and_selects_it() {
        let (mut state, dir) = open_folder_state("focus-file");
        let other = crate::testutil::scratch_dir("files-focus-file-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let _ = state.update(Message::FolderOpenedInNewTab(Some((
            other.to_path_buf(),
            Scan {
                files: vec![other.join("note.md")],
                unreadable: vec![],
            },
        ))));
        assert_eq!(state.tabs.active_index(), Some(1));

        // STORY-018.03 AC#3: `b.md` lives in tab 0's folder, so opening it focuses tab 0 and
        // selects it there, rather than starting a fresh scan.
        let _ = state.update(Message::FileOpened(Some(dir.join("b.md"))));
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.tabs.active_index(), Some(0));
        assert_eq!(state.nav.cursor, Some(dir.join("b.md")));
    }

    #[test]
    fn a_rescan_is_skipped_while_one_is_running_and_outside_a_folder() {
        let mut welcome = State::blank();
        let _ = welcome.update(Message::FolderPoll);
        assert!(
            !welcome.nav.scan_in_flight,
            "nothing to scan on the welcome screen"
        );
        let (mut state, _dir) = open_folder_state("poll");
        let _ = state.update(Message::FolderPoll);
        assert!(state.nav.scan_in_flight);
        let _ = state.update(Message::FolderPoll);
        assert!(
            state.nav.scan_in_flight,
            "a second poll does not start another scan"
        );
    }

    #[test]
    fn a_finished_rescan_updates_the_list_and_remembers_how_long_it_took() {
        let (mut state, dir) = open_folder_state("scanned");
        state.nav.scan_in_flight = true;
        std::fs::write(dir.join("c.md"), "# c").unwrap();
        let files = vec![dir.join("a.md"), dir.join("b.md"), dir.join("c.md")];
        let _ = state.update(Message::FolderScanned(
            dir.to_path_buf(),
            files.clone(),
            Duration::from_millis(40),
        ));
        assert_eq!(files_of(&state), files);
        assert!(!state.nav.scan_in_flight);
        assert_eq!(state.nav.last_scan, Duration::from_millis(40));
        assert!(
            selected_of(&state).is_some(),
            "a still-listed selection stays"
        );
    }

    #[test]
    fn a_rescan_that_changes_the_file_list_refreshes_git_status() {
        let (mut state, dir) = open_folder_state("scanned-changed");
        std::fs::write(dir.join("c.md"), "# c").unwrap();
        let files = vec![dir.join("a.md"), dir.join("b.md"), dir.join("c.md")];
        let _ = state.update(Message::FolderScanned(
            dir.to_path_buf(),
            files,
            Duration::ZERO,
        ));
        // TASK-041: the scan found something different (another process committed, stashed, or
        // switched branches), so the git status footer is stale and needs refreshing.
        assert!(state.git_loading);
    }

    #[test]
    fn a_rescan_that_finds_the_same_files_does_not_refresh_git_status() {
        let (mut state, dir) = open_folder_state("scanned-unchanged");
        let files = files_of(&state);
        let _ = state.update(Message::FolderScanned(
            dir.to_path_buf(),
            files,
            Duration::ZERO,
        ));
        assert!(!state.git_loading);
    }

    #[test]
    fn a_rescan_that_drops_the_open_file_clears_it_and_says_so() {
        let (mut state, dir) = open_folder_state("removed");
        std::fs::remove_file(dir.join("a.md")).unwrap();
        let _ = state.update(Message::FolderScanned(
            dir.to_path_buf(),
            vec![dir.join("b.md")],
            Duration::ZERO,
        ));
        assert_eq!(selected_of(&state), None);
        assert_eq!(files_of(&state), vec![dir.join("b.md")]);
        assert!(
            state
                .error
                .as_ref()
                .unwrap()
                .message
                .contains("was removed")
        );
    }

    #[test]
    fn a_rescan_of_a_folder_that_is_no_longer_open_is_ignored() {
        let (mut state, dir) = open_folder_state("stale");
        let other = crate::testutil::scratch_dir("files-other");
        let before = files_of(&state);
        let _ = state.update(Message::FolderScanned(
            other.to_path_buf(),
            vec![other.join("x.md")],
            Duration::from_secs(2),
        ));
        assert_eq!(files_of(&state), before);
        assert!(state.error.is_none());
        let _ = dir;
    }

    #[test]
    fn a_folder_that_vanishes_is_reported_with_a_way_to_reopen_it() {
        let (mut state, dir) = open_folder_state("vanished");
        let root = dir.to_path_buf();
        std::fs::remove_dir_all(&root).unwrap();
        let _ = state.update(Message::FolderScanned(root, vec![], Duration::ZERO));
        let notice = state.error.as_ref().expect("an error notice");
        assert!(notice.message.contains("Folder is unavailable"));
        assert!(matches!(notice.retry, Some(Message::OpenRecent(_))));
    }

    #[test]
    fn the_current_view_stays_until_the_background_open_finishes() {
        let (mut state, _dir) = open_folder_state("stays");
        let other = crate::testutil::scratch_dir("files-next");
        std::fs::write(other.join("n.md"), "# n").unwrap();
        let before = files_of(&state);
        let _ = state.update(Message::OpenRecent(folder_item(&other)));
        assert_eq!(files_of(&state), before, "nothing changes while it opens");
        assert_eq!(
            state.nav.opening.as_ref().map(OpenRequest::label),
            other
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        );
        state.complete_pending_open();
        // Opening normalizes the path (macOS spells /var as /private/var).
        let real = std::fs::canonicalize(other.join("n.md")).unwrap();
        assert_eq!(files_of(&state), vec![real]);
        assert!(state.nav.opening.is_none());
    }

    #[test]
    fn a_slower_earlier_open_cannot_replace_a_newer_one() {
        let first = crate::testutil::scratch_dir("files-first");
        let second = crate::testutil::scratch_dir("files-second");
        std::fs::write(first.join("one.md"), "# 1").unwrap();
        std::fs::write(second.join("two.md"), "# 2").unwrap();
        let mut state = State::blank();
        let rules = state.config.scan_rules();
        let _ = state.update(Message::OpenRecent(folder_item(&first)));
        let earlier = (
            state.nav.open_generation,
            OpenRequest::from_recent(&folder_item(&first)),
        );
        let _ = state.update(Message::OpenRecent(folder_item(&second)));
        // The first result arrives late and is ignored; the second is still pending.
        let late = LoadedWorkspace::ready(earlier.1.run(&rules));
        let _ = state.update(Message::WorkspaceOpened(earlier.0, earlier.1, late));
        assert!(matches!(state.mode, Mode::Welcome));
        assert!(state.nav.opening.is_some());
        state.complete_pending_open();
        let real = std::fs::canonicalize(second.join("two.md")).unwrap();
        assert_eq!(files_of(&state), vec![real]);
    }

    #[test]
    fn double_clicking_a_different_file_opens_it_already_editing() {
        let (mut state, dir) = open_folder_state("double-click");
        let _ = state.update(Message::FileDoubleClicked(dir.join("b.md")));
        assert!(state.nav.edit_after_load);
        let doc = Document::open(dir.join("b.md")).unwrap();
        let _ = state.update(Message::DocumentLoaded(
            state.nav.load_generation,
            LoadedDocument::ready(Ok(doc)),
        ));
        assert!(state.editing, "the double-click's intent survives the load");
        assert!(!state.nav.edit_after_load, "consumed once acted on");
    }

    #[test]
    fn double_clicking_opens_the_configured_external_editor_instead() {
        let (mut state, dir) = open_folder_state("double-click-external");
        state.opener = Box::new(crate::testutil::RecordingOpener::default());
        state.config.editing.default_editor = Some("code".to_string());
        let _ = state.update(Message::FileDoubleClicked(dir.join("b.md")));
        assert!(
            !state.nav.edit_after_load,
            "an external editor never starts the built-in one"
        );
        assert!(!state.editing);
    }

    #[test]
    fn a_failed_load_does_not_leave_edit_after_load_stuck() {
        let (mut state, dir) = open_folder_state("double-click-fail");
        let _ = state.update(Message::FileDoubleClicked(dir.join("b.md")));
        assert!(state.nav.edit_after_load);
        let _ = state.update(Message::DocumentLoaded(
            state.nav.load_generation,
            LoadedDocument::ready(Err(crate::domain::document::DocumentError {
                path: dir.join("b.md"),
                source: std::io::Error::other("boom"),
            })),
        ));
        assert!(!state.nav.edit_after_load);
        assert!(!state.editing);
    }

    #[test]
    fn the_open_document_changing_on_disk_externally_refreshes_git_status() {
        let (mut state, dir) = open_folder_state("reload-external-change");
        std::fs::write(dir.join("a.md"), "# a changed externally").unwrap();
        let reloaded = Document::open(dir.join("a.md")).unwrap();
        // TASK-041: the external edit (e.g. a `git checkout`/`stash`/`pull` run in a terminal)
        // reached the app via the reload poll's `DocumentReloaded`, same as it would in the app.
        let _ = state.update(Message::DocumentReloaded(LoadedDocument::ready(Ok(
            reloaded,
        ))));
        assert!(state.git_loading);
    }

    #[test]
    fn a_reload_reply_for_a_document_that_is_no_longer_open_does_not_refresh_git_status() {
        let (mut state, dir) = open_folder_state("reload-stale");
        let other = Document::open(dir.join("b.md")).unwrap();
        let _ = state.update(Message::DocumentReloaded(LoadedDocument::ready(Ok(other))));
        assert!(!state.git_loading);
    }

    #[test]
    fn reloading_the_same_document_keeps_its_diagram_source_toggle() {
        let (mut state, dir) = open_folder_state("reload-same-keeps-toggle");
        state
            .diagrams_shown_as_source
            .insert("flowchart LR\nA --> B".to_string());
        let reloaded = Document::open(dir.join("a.md")).unwrap();
        let _ = state.document_loaded(
            state.nav.load_generation,
            LoadedDocument::ready(Ok(reloaded)),
        );
        assert!(
            state
                .diagrams_shown_as_source
                .contains("flowchart LR\nA --> B")
        );
    }

    #[test]
    fn opening_a_different_document_clears_the_diagram_source_toggle() {
        let (mut state, dir) = open_folder_state("open-different-clears-toggle");
        state
            .diagrams_shown_as_source
            .insert("flowchart LR\nA --> B".to_string());
        let other = Document::open(dir.join("b.md")).unwrap();
        let _ = state.document_loaded(state.nav.load_generation, LoadedDocument::ready(Ok(other)));
        assert!(state.diagrams_shown_as_source.is_empty());
    }

    // STORY-069: Recent grouped by workspace.

    #[test]
    fn selecting_a_file_in_the_tree_also_remembers_it_as_a_file_entry() {
        let (mut state, dir) = open_folder_state("tree-select-remembers-file");
        let _ = state.update(Message::FileSelected(dir.join("b.md")));
        let doc = Document::open(dir.join("b.md")).unwrap();
        let _ = state.document_loaded(state.nav.load_generation, LoadedDocument::ready(Ok(doc)));
        // `remember_file_in` canonicalizes what it stores (STORY-069 D4/F6), so the expected
        // paths must be too, or this fails wherever the raw and canonical forms of the scratch
        // dir differ textually (e.g. an 8.3 short name on Windows).
        let b_md = crate::domain::recent::absolute(&dir.join("b.md"));
        let root = crate::domain::recent::absolute(dir.path());
        assert!(
            state
                .recents
                .iter()
                .any(|item| item.kind == RecentKind::File
                    && item.path == b_md
                    && item.root.as_deref() == Some(root.as_path()))
        );
    }

    #[test]
    fn activating_a_file_inside_the_open_workspace_stays_rooted_and_keeps_recent() {
        let (mut state, dir) = open_folder_state("activate-here-file");
        state.gutters.left_tab = LeftTab::Recent;
        let item = RecentItem::file(dir.join("b.md"), dir.to_path_buf());
        let _ = state.update(Message::ActivateRecent(item));
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert!(state.menus.dialog.is_none());
        assert_eq!(
            state.nav.cursor.as_deref(),
            Some(dir.join("b.md").as_path())
        );
        match &state.mode {
            Mode::Folder { root, .. } => assert_eq!(root, &dir.to_path_buf()),
            Mode::Welcome => panic!("still in folder mode"),
        }
    }

    #[test]
    fn activating_a_nested_folder_inside_the_open_workspace_expands_and_selects_it() {
        let (mut state, dir) = open_folder_state("activate-here-folder");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/c.md"), "# c").unwrap();
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(dir.join("sub/c.md"));
        }
        state.gutters.left_tab = LeftTab::Recent;
        let item = RecentItem::folder(dir.join("sub"), None);
        let _ = state.update(Message::ActivateRecent(item));
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert_eq!(state.nav.cursor.as_deref(), Some(dir.join("sub").as_path()));
        assert!(state.nav.expanded.contains(&dir.join("sub")));
        assert_eq!(
            selected_of(&state),
            None,
            "the folder's stats show, not a document"
        );
    }

    #[test]
    fn activating_an_entry_from_another_tabs_folder_opens_it_in_a_new_tab_at_once() {
        let (mut state, _dir) = open_folder_state("activate-elsewhere");
        let other = crate::testutil::scratch_dir("files-elsewhere-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let item = RecentItem::file(other.join("note.md"), other.to_path_buf());
        let _ = state.update(Message::ActivateRecent(item));
        // STORY-018.03 AC#4: no "switch workspace" dialog any more -- a new tab opens at once.
        assert!(state.menus.dialog.is_none());
        assert!(state.nav.opening.is_some());
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.tabs.active_index(), Some(1));
    }

    #[test]
    fn opening_an_entry_from_elsewhere_opens_the_other_folder_and_keeps_recent() {
        let (mut state, _dir) = open_folder_state("activate-elsewhere-confirm");
        let other = crate::testutil::scratch_dir("files-elsewhere-confirm-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let item = RecentItem::file(other.join("note.md"), other.to_path_buf());
        state.gutters.left_tab = LeftTab::Recent;
        let _ = state.update(Message::ActivateRecent(item));
        state.complete_pending_open();
        // `open_folder` canonicalizes what it restores, so the expected path must be too (see
        // `selecting_a_file_in_the_tree_also_remembers_it_as_a_file_entry`).
        let note_md = crate::domain::recent::absolute(&other.join("note.md"));
        assert_eq!(selected_of(&state), Some(note_md));
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
    }

    #[test]
    fn an_entry_from_elsewhere_while_dirty_parks_the_dirty_tab_without_asking() {
        let (mut state, dir) = open_folder_state("activate-elsewhere-dirty");
        make_dirty(&mut state);
        let other = crate::testutil::scratch_dir("files-elsewhere-dirty-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let item = RecentItem::file(other.join("note.md"), other.to_path_buf());
        let _ = state.update(Message::ActivateRecent(item));
        // STORY-018.03 AC#4/doc-008: opening a new tab never asks about the tab being left --
        // the same rule as switching tabs. The dirty edit is parked, not discarded.
        assert!(state.menus.dialog.is_none());
        assert!(state.nav.opening.is_some());
        assert_eq!(state.tabs.len(), 2);
        let _ = state.switch_tab(0);
        assert!(
            state
                .edit
                .as_ref()
                .is_some_and(crate::domain::edit::EditSession::is_dirty),
            "the dirty edit survived, parked"
        );
        match &state.mode {
            Mode::Folder { root, .. } => assert_eq!(root, &dir.to_path_buf()),
            Mode::Welcome => panic!("expected the first tab's folder back"),
        }
    }

    #[test]
    fn finder_and_retry_opens_never_ask_before_switching() {
        let (mut state, _dir) = open_folder_state("raw-open-no-dialog");
        let other = crate::testutil::scratch_dir("files-raw-open-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        let item = RecentItem::file(other.join("note.md"), other.to_path_buf());
        let _ = state.update(Message::OpenRecent(item));
        assert!(state.menus.dialog.is_none());
        assert!(state.nav.opening.is_some());
    }

    /// The paths Recent lists on screen, top to bottom.
    fn shown_paths(state: &State) -> Vec<PathBuf> {
        state
            .shown_recents()
            .iter()
            .map(|item| item.path.clone())
            .collect()
    }

    /// An open folder with `a.md` then `b.md` remembered in it, Recent showing.
    fn browsing_recent(name: &str) -> (State, crate::testutil::ScratchDir, RecentItem) {
        let (mut state, dir) = open_folder_state(name);
        // Canonical, as `remember` stores them: macOS reaches the temp dir through a symlink.
        let entry = |file: &str| {
            RecentItem::file(recent::absolute(&dir.join(file)), recent::absolute(&dir))
        };
        state.recents = vec![entry("a.md"), entry("b.md")];
        if let Mode::Folder { root, .. } = &mut state.mode {
            *root = recent::absolute(&dir);
        }
        let _ = state.update(Message::SelectLeftTab(LeftTab::Recent));
        let item = state.recents[1].clone();
        (state, dir, item)
    }

    /// What `FileSelected` leads to once its load lands: the entry moves to the front.
    fn remember_opened(state: &mut State, dir: &std::path::Path) {
        state.remember_file_in(dir.join("b.md"), dir.to_path_buf());
    }

    #[test]
    fn picking_from_recent_holds_the_list_order_until_recent_is_switched_to_again() {
        let (mut state, dir, item) = browsing_recent("recent-hold");
        let before = shown_paths(&state);
        let _ = state.update(Message::ActivateRecent(item.clone()));
        remember_opened(&mut state, &dir);
        assert_eq!(shown_paths(&state)[..2], before[..2], "rows stay put");
        assert_ne!(state.recents[0].path, before[0], "stored order moved on");

        let _ = state.update(Message::SelectLeftTab(LeftTab::Files));
        let _ = state.update(Message::SelectLeftTab(LeftTab::Recent));
        assert_eq!(shown_paths(&state)[0], state.recents[0].path);
    }

    #[test]
    fn arrows_follow_the_held_order() {
        let (mut state, dir, item) = browsing_recent("recent-hold-arrows");
        let _ = state.update(Message::ActivateRecent(item));
        remember_opened(&mut state, &dir);
        let _ = state.move_recent_selection(-1);
        assert_eq!(
            state.nav.recent_cursor,
            Some(recent::absolute(&dir.join("a.md"))),
            "up from the picked second row reaches the first"
        );
    }

    #[test]
    fn files_scrolls_to_a_recent_pick_when_next_shown() {
        let (mut state, _dir, item) = browsing_recent("recent-reveal");
        let _ = state.update(Message::ActivateRecent(item));
        assert!(state.nav.reveal_in_files, "waits while Files is off screen");
        let _ = state.update(Message::SelectLeftTab(LeftTab::Files));
        assert!(!state.nav.reveal_in_files);
    }

    #[test]
    fn a_recent_pick_from_a_menu_leaves_a_hidden_sidebar_hidden() {
        let (mut state, _dir) = open_folder_state("recent-hidden");
        let other = crate::testutil::scratch_dir("files-recent-hidden-other");
        std::fs::write(other.join("note.md"), "# note").unwrap();
        state.gutters.close(GutterSide::Left);
        let item = RecentItem::file(other.join("note.md"), other.to_path_buf());
        let _ = state.update(Message::ActivateRecent(item));
        state.complete_pending_open();
        assert!(!state.layout_plan().shows(GutterSide::Left));
        assert_eq!(state.gutters.left_tab, LeftTab::Files, "tab unchanged");
    }

    #[test]
    fn a_folder_from_another_workspace_keeps_recent_showing() {
        let (mut state, _dir) = open_folder_state("recent-other-folder");
        let other = crate::testutil::scratch_dir("files-recent-other-folder");
        state.gutters.left_tab = LeftTab::Recent;
        let _ = state.update(Message::ActivateRecent(folder_item(&other)));
        state.complete_pending_open();
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
    }

    #[test]
    fn keeping_the_view_survives_opening_elsewhere_while_dirty() {
        let (mut state, _dir) = open_folder_state("recent-dirty-view");
        make_dirty(&mut state);
        let other = crate::testutil::scratch_dir("files-recent-dirty-view");
        state.gutters.left_tab = LeftTab::Recent;
        let _ = state.update(Message::ActivateRecent(folder_item(&other)));
        state.complete_pending_open();
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
    }

    #[test]
    fn picking_on_welcome_opens_at_once_and_shows_recent() {
        let mut state = State::blank();
        let other = crate::testutil::scratch_dir("files-welcome-pick");
        let _ = state.update(Message::ActivateRecent(folder_item(&other)));
        assert!(state.menus.dialog.is_none(), "nothing to close");
        state.complete_pending_open();
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
    }

    #[test]
    fn previews_as_image_matches_only_unclaimed_image_extensions() {
        assert!(previews_as_image(Path::new("a.png")));
        assert!(previews_as_image(Path::new("b.SVG")));
        assert!(!previews_as_image(Path::new("c.md")));
        assert!(!previews_as_image(Path::new("d.txt")));
    }

    #[test]
    fn selecting_an_image_file_shows_a_loading_preview_instead_of_opening_a_document() {
        let (mut state, dir) = open_folder_state("image-select");
        std::fs::write(dir.join("photo.png"), b"not a real png, extension only").unwrap();
        let _ = state.update(Message::FileSelected(dir.join("photo.png")));
        assert_eq!(state.nav.cursor, Some(dir.join("photo.png")));
        // The open *document* is untouched: an image never becomes one.
        assert_eq!(selected_of(&state), Some(dir.join("a.md")));
        let preview = state
            .image_preview
            .as_ref()
            .expect("preview starts loading");
        assert_eq!(preview.path, dir.join("photo.png"));
        assert!(matches!(
            preview.state,
            crate::ui::images::ImagePreviewState::Loading
        ));
    }

    #[test]
    fn selecting_a_document_after_an_image_clears_the_preview() {
        let (mut state, dir) = open_folder_state("image-then-doc");
        std::fs::write(dir.join("photo.png"), b"stub").unwrap();
        let _ = state.update(Message::FileSelected(dir.join("photo.png")));
        assert!(state.image_preview.is_some());
        let _ = state.update(Message::FileSelected(dir.join("b.md")));
        assert!(state.image_preview.is_none());
    }

    #[test]
    fn double_clicking_an_image_opens_the_preview_pane_not_an_editor() {
        let (mut state, dir) = open_folder_state("image-double-click");
        std::fs::write(dir.join("photo.png"), b"stub").unwrap();
        let _ = state.update(Message::FileDoubleClicked(dir.join("photo.png")));
        assert!(state.image_preview.is_some());
    }

    #[test]
    fn a_stale_image_preview_load_is_ignored_once_the_selection_moved_on() {
        let (mut state, dir) = open_folder_state("image-stale-load");
        std::fs::write(dir.join("a.png"), b"stub-a").unwrap();
        std::fs::write(dir.join("b.png"), b"stub-b").unwrap();
        let _ = state.update(Message::FileSelected(dir.join("a.png")));
        let _ = state.update(Message::FileSelected(dir.join("b.png")));
        let handle = iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]);
        let _ = state.update(Message::ImagePreviewLoaded(
            dir.join("a.png"),
            Ok(crate::ui::images::Loaded::Raster(handle)),
        ));
        let preview = state.image_preview.as_ref().unwrap();
        assert_eq!(preview.path, dir.join("b.png"));
        assert!(matches!(
            preview.state,
            crate::ui::images::ImagePreviewState::Loading
        ));
    }

    #[test]
    fn a_matching_image_preview_load_lands_as_ready() {
        let (mut state, dir) = open_folder_state("image-load-ok");
        std::fs::write(dir.join("a.png"), b"stub").unwrap();
        let _ = state.update(Message::FileSelected(dir.join("a.png")));
        let handle = iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]);
        let _ = state.update(Message::ImagePreviewLoaded(
            dir.join("a.png"),
            Ok(crate::ui::images::Loaded::Raster(handle)),
        ));
        let preview = state.image_preview.as_ref().unwrap();
        assert!(matches!(
            preview.state,
            crate::ui::images::ImagePreviewState::Ready(_)
        ));
    }

    #[test]
    fn a_changed_scan_starts_thumbnails_for_its_image_files() {
        let (mut state, dir) = open_folder_state("thumbnails-scan");
        std::fs::write(dir.join("photo.png"), b"stub").unwrap();
        let files = vec![dir.join("a.md"), dir.join("b.md"), dir.join("photo.png")];
        let _ = state.folder_scanned(dir.to_path_buf(), files, Duration::from_millis(1));
        assert!(state.thumbnails.slot(&dir.join("photo.png")).is_some());
    }
}
