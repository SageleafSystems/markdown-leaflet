// SPDX-License-Identifier: GPL-3.0-or-later
//! Folder tree selection, search, and keyboard navigation.

use crate::app::{
    CONTENT_SEARCH_DEBOUNCE, Message, Mode, NAV_DEBOUNCE, PendingDiscard, SEARCH_INPUT, State,
};
use crate::domain::folder::{
    FolderNode, NavEntry, NavLayout, scan_content_matches, selection_target,
};
use crate::gutter::{GutterSide, LeftTab};
use crate::ui::nav_scroll::{NAV_SCROLL, RECENT_CURSOR, RECENT_SCROLL, RevealCursor};
use iced::Task;

impl State {
    /// Only a row in the current Files list may receive a keyboard file action.
    pub(crate) fn visible_files_target(&self) -> Option<std::path::PathBuf> {
        let Mode::Folder {
            root,
            files,
            query,
            selected,
        } = &self.mode
        else {
            return None;
        };
        let target = self
            .nav
            .cursor
            .as_ref()
            .or_else(|| selected.as_ref().map(|doc| &doc.path))?;
        let visible = if self.nav.layout.is_flat(query) {
            self.visible_matches(root, files, query).contains(&target)
        } else {
            let mut entries = Vec::new();
            FolderNode::from_files(root, files).visible_entries(
                root,
                &self.nav.expanded,
                &mut entries,
            );
            entries.iter().any(|entry| entry.path() == target)
        };
        visible.then(|| target.clone())
    }

    /// Clears the open document and any in-flight load when the nav cursor lands on a folder
    /// (issue #103): the preview shows that folder's stats instead, and a stale load landing
    /// later must not flip the view back to a loading spinner or an old file.
    fn deselect_for_folder(&mut self) {
        if let Mode::Folder { selected, .. } = &mut self.mode {
            *selected = None;
        }
        self.nav.loading = false;
        self.nav.load_generation = self.nav.load_generation.wrapping_add(1);
        self.edit = None;
        self.editing = false;
        self.edit_border.snap_to(0.0);
    }

    pub(crate) fn select_folder(&mut self, path: std::path::PathBuf) -> Task<Message> {
        if let Some(guard) = self.guard_dirty_action(PendingDiscard::SelectFolder(path.clone())) {
            return guard;
        }
        self.nav.cursor = Some(path);
        self.nav.invalidate_pending();
        self.deselect_for_folder();
        iced::advanced::widget::operate(RevealCursor::new()).map(Message::NavCursorLocated)
    }

    /// Starts a debounced background scan of the open folder's files for `query` (task #33).
    /// Reading every file happens off the UI thread, after `CONTENT_SEARCH_DEBOUNCE` of no
    /// further change; the generation bump means a scan this call supersedes, however long it
    /// takes, is dropped by `ContentSearchCompleted` rather than overwriting newer results.
    fn request_content_scan(&mut self, query: String) -> Task<Message> {
        self.nav.content_search_generation = self.nav.content_search_generation.wrapping_add(1);
        let generation = self.nav.content_search_generation;
        let Mode::Folder { files, .. } = &self.mode else {
            return Task::none();
        };
        let files = files.clone();
        Task::perform(
            async move {
                tokio::time::sleep(CONTENT_SEARCH_DEBOUNCE).await;
                let scan_query = query.clone();
                let matches =
                    tokio::task::spawn_blocking(move || scan_content_matches(&files, &scan_query))
                        .await
                        .unwrap_or_default();
                (generation, query, matches)
            },
            |(generation, query, matches)| {
                Message::ContentSearchCompleted(generation, query, matches)
            },
        )
    }

    pub(crate) fn update_navigation(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NavCommit(generation, path) => {
                if generation == self.nav.generation
                    && self.nav.cursor.as_ref() == Some(&path)
                    && self.gutters.left_tab == LeftTab::Files
                    && self.layout_plan().shows(GutterSide::Left)
                {
                    self.update(Message::FileSelected(path))
                } else {
                    Task::none()
                }
            }
            Message::NavCursorLocated(Some(offset)) => iced::widget::operation::scroll_to(
                NAV_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(offset),
                },
            ),
            Message::RecentCursorLocated(Some(offset)) => iced::widget::operation::scroll_to(
                RECENT_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(offset),
                },
            ),
            Message::NavCursorLocated(None) | Message::RecentCursorLocated(None) => Task::none(),
            Message::ToggleFolder(path) => {
                if let Some(guard) =
                    self.guard_dirty_action(PendingDiscard::ToggleFolder(path.clone()))
                {
                    return guard;
                }
                self.nav.cursor = Some(path.clone());
                self.nav.invalidate_pending();
                if !self.nav.expanded.insert(path.clone()) {
                    self.nav.expanded.remove(&path);
                }
                self.deselect_for_folder();
                Task::none()
            }
            Message::SetNavLayout(layout) => {
                self.nav.layout = layout;
                // A flat list has no folder rows, so a cursor left on one would highlight nothing.
                if layout == NavLayout::List
                    && let Mode::Folder { files, .. } = &self.mode
                    && self
                        .nav
                        .cursor
                        .as_ref()
                        .is_some_and(|cursor| !files.contains(cursor))
                {
                    self.nav.cursor = None;
                    self.nav.invalidate_pending();
                }
                Task::none()
            }
            Message::SearchChanged(new_query) => {
                let mut content_scan = Task::none();
                if let Mode::Folder { query, .. } = &mut self.mode {
                    // Only the first character reveals Files; later keystrokes must not
                    // pull it back over a panel the user has since switched to.
                    let starting = query.trim().is_empty() && !new_query.trim().is_empty();
                    query.clone_from(&new_query);
                    if starting {
                        self.gutters.left_tab = LeftTab::Files;
                        self.gutters.reveal(GutterSide::Left);
                    }
                    self.nav.cursor = None;
                    self.nav.invalidate_pending();
                    if self.nav.search_scope.needs_content_scan() {
                        content_scan = self.request_content_scan(new_query);
                    }
                }
                content_scan
            }
            Message::SearchCleared => {
                let cleared = self.update(Message::SearchChanged(String::new()));
                // Clicking the × would otherwise leave the field unfocused; Escape keeps it.
                Task::batch([cleared, iced::widget::operation::focus(SEARCH_INPUT)])
            }
            Message::SearchScopeToggled => {
                self.nav.search_scope = self.nav.search_scope.toggled();
                self.nav.cursor = None;
                self.nav.invalidate_pending();
                if matches!(self.mode, Mode::Folder { .. }) {
                    self.gutters.left_tab = LeftTab::Files;
                    self.gutters.reveal(GutterSide::Left);
                }
                let scan = match &self.mode {
                    Mode::Folder { query, .. } if self.nav.search_scope.needs_content_scan() => {
                        self.request_content_scan(query.clone())
                    }
                    _ => Task::none(),
                };
                // The scope button sits outside the text field; clicking it would otherwise blur
                // the field (iced moves focus to whatever was just clicked), so explicitly put
                // focus back in the search field — activating it, if it wasn't focused already.
                Task::batch([scan, iced::widget::operation::focus(SEARCH_INPUT)])
            }
            Message::ContentSearchCompleted(generation, query, matches) => {
                if generation == self.nav.content_search_generation {
                    self.nav.content_query = query;
                    self.nav.content_matches = matches;
                }
                Task::none()
            }
            _ => unreachable!("navigation messages are routed by State::update"),
        }
    }

    pub(crate) fn move_nav_selection(&mut self, direction: isize) -> Task<Message> {
        let Mode::Folder {
            root,
            files,
            query,
            selected,
        } = &self.mode
        else {
            return Task::none();
        };
        let matches: Vec<NavEntry> = if self.nav.layout.is_flat(query) {
            self.visible_matches(root, files, query)
                .into_iter()
                .cloned()
                .map(NavEntry::File)
                .collect()
        } else {
            let mut visible = Vec::new();
            FolderNode::from_files(root, files).visible_entries(
                root,
                &self.nav.expanded,
                &mut visible,
            );
            visible
        };
        let selected_path = self
            .nav
            .cursor
            .as_deref()
            .or_else(|| selected.as_ref().map(|doc| doc.path.as_path()));
        let Some(next) = selection_target(&matches, selected_path, direction).cloned() else {
            return Task::none();
        };
        match next {
            NavEntry::Folder(path) => self.select_folder(path),
            NavEntry::File(path) => {
                self.nav.cursor = Some(path.clone());
                self.nav.invalidate_pending();
                let reveal = iced::advanced::widget::operate(RevealCursor::new())
                    .map(Message::NavCursorLocated);
                let generation = self.nav.generation;
                let commit = Task::perform(
                    async move {
                        tokio::time::sleep(NAV_DEBOUNCE).await;
                        (generation, path)
                    },
                    |(generation, path)| Message::NavCommit(generation, path),
                );
                Task::batch([reveal, commit])
            }
        }
    }

    /// Recent follows the same clamped arrow behavior as Files, with an independent cursor —
    /// walking the current workspace's group then every other workspace's, the same order the
    /// panel renders them in (STORY-069 F7), rather than `self.recents`' raw storage order.
    pub(crate) fn move_recent_selection(&mut self, direction: isize) -> Task<Message> {
        let recents = self.shown_recents();
        let order = crate::domain::recent::grouped_order(&recents, self.root());
        if order.is_empty() {
            self.nav.recent_cursor = None;
            return Task::none();
        }
        let index = order
            .iter()
            .position(|item| Some(&item.path) == self.nav.recent_cursor.as_ref());
        let next = match index {
            Some(index) => index.saturating_add_signed(direction).min(order.len() - 1),
            None if direction < 0 => order.len() - 1,
            None => 0,
        };
        self.nav.recent_cursor = Some(order[next].path.clone());
        iced::advanced::widget::operate(RevealCursor::for_ids(RECENT_SCROLL, RECENT_CURSOR))
            .map(Message::RecentCursorLocated)
    }

    pub(crate) fn navigate_folder(&mut self, right: bool) -> Task<Message> {
        let Mode::Folder {
            root, files, query, ..
        } = &self.mode
        else {
            return Task::none();
        };
        if self.nav.layout.is_flat(query) {
            return Task::none();
        }
        let Some(cursor) = self.nav.cursor.clone() else {
            return Task::none();
        };
        let tree = FolderNode::from_files(root, files);
        let mut entries = Vec::new();
        tree.visible_entries(root, &self.nav.expanded, &mut entries);
        let entry = entries.iter().find(|entry| entry.path() == cursor);
        match entry {
            Some(NavEntry::Folder(path)) if right => {
                self.nav.expanded.insert(path.clone());
            }
            Some(NavEntry::Folder(path)) if self.nav.expanded.remove(path) => {}
            Some(_) => {
                let parent = cursor.parent().filter(|path| {
                    *path != root
                        && entries.iter().any(
                            |entry| matches!(entry, NavEntry::Folder(folder) if folder == *path),
                        )
                });
                if !right && let Some(parent) = parent {
                    self.nav.cursor = Some(parent.to_path_buf());
                    self.nav.invalidate_pending();
                }
            }
            None => {}
        }
        Task::none()
    }

    /// Folds or unfolds the nav cursor's folder. `None` (rather than `Task::none()`) says the
    /// cursor isn't on a folder at all, so the caller (`Command::NavToggleFolder`) can fall back
    /// to Tab's other meaning: focusing the next heading/image in the document (issue #116).
    pub(crate) fn toggle_nav_folder(&mut self) -> Option<Task<Message>> {
        let Mode::Folder {
            root, files, query, ..
        } = &self.mode
        else {
            return None;
        };
        if self.nav.layout.is_flat(query) {
            return None;
        }
        let cursor = self.nav.cursor.clone()?;
        let mut entries = Vec::new();
        FolderNode::from_files(root, files).visible_entries(root, &self.nav.expanded, &mut entries);
        entries
            .iter()
            .any(|entry| matches!(entry, NavEntry::Folder(path) if path == &cursor))
            .then(|| self.update(Message::ToggleFolder(cursor)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Dialog;
    use crate::domain::folder::SearchScope;
    use crate::layout::Viewport;
    use iced::widget::text_editor::{Action, Edit, Motion};
    use std::path::PathBuf;

    fn folder_state() -> State {
        let mut state = State::blank();
        state.viewport = Viewport::new(900.0);
        state.mode = Mode::Folder {
            root: PathBuf::from("/notes"),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.gutters.sidebar_visible = true;
        state.gutters.inspector_visible = true;
        state.gutters.active = GutterSide::Right;
        state
    }

    #[test]
    fn the_first_character_reveals_files() {
        let mut state = folder_state();
        let _ = state.update_navigation(Message::SearchChanged("a".into()));
        assert_eq!(state.gutters.active, GutterSide::Left);
    }

    #[test]
    fn toolbar_search_from_recent_shows_matching_files_and_keeps_query() {
        let mut state = folder_state();
        state.gutters.left_tab = LeftTab::Recent;
        if let Mode::Folder { files, .. } = &mut state.mode {
            *files = vec!["/notes/alpha.md".into(), "/notes/beta.md".into()];
        }
        state.search_focused = true;

        let _ = state.update_navigation(Message::SearchChanged("beta".into()));

        let Mode::Folder {
            root, files, query, ..
        } = &state.mode
        else {
            panic!("folder mode");
        };
        assert_eq!(query, "beta");
        assert!(state.search_focused);
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        assert_eq!(state.visible_matches(root, files, query), vec![&files[1]]);
    }

    #[test]
    fn first_toolbar_character_opens_collapsed_files_gutter() {
        let mut state = folder_state();
        state.gutters.sidebar_visible = false;
        state.gutters.left_tab = LeftTab::Recent;

        let _ = state.update_navigation(Message::SearchChanged("a".into()));

        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        assert!(state.layout_plan().shows(GutterSide::Left));
    }

    #[test]
    fn scope_toggle_from_recent_shows_files_and_keeps_search_focus() {
        let mut state = folder_state();
        state.gutters.left_tab = LeftTab::Recent;
        state.gutters.sidebar_visible = false;
        let _ = state.update_navigation(Message::SearchChanged("a".into()));
        state.gutters.left_tab = LeftTab::Recent;
        state.gutters.sidebar_visible = false;
        state.search_focused = true;

        let _ = state.update_navigation(Message::SearchScopeToggled);

        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        assert!(state.layout_plan().shows(GutterSide::Left));
        assert!(state.search_focused);
        assert!(matches!(&state.mode, Mode::Folder { query, .. } if query == "a"));
    }

    #[test]
    fn later_keystrokes_do_not_pull_files_back_over_another_panel() {
        let mut state = folder_state();
        let _ = state.update_navigation(Message::SearchChanged("a".into()));
        state.gutters.reveal(GutterSide::Right);
        state.gutters.left_tab = LeftTab::Recent;
        let _ = state.update_navigation(Message::SearchChanged("ab".into()));
        assert_eq!(state.gutters.active, GutterSide::Right);
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
    }

    #[test]
    fn clearing_the_search_does_not_reveal_files() {
        let mut state = folder_state();
        let _ = state.update_navigation(Message::SearchChanged("a".into()));
        state.gutters.reveal(GutterSide::Right);
        let _ = state.update_navigation(Message::SearchChanged(String::new()));
        assert_eq!(state.gutters.active, GutterSide::Right);
    }

    #[test]
    fn the_scope_toggle_cycles_titles_content_both_and_back() {
        let mut state = folder_state();
        assert_eq!(state.nav.search_scope, SearchScope::Titles);
        let _ = state.update_navigation(Message::SearchScopeToggled);
        assert_eq!(state.nav.search_scope, SearchScope::Content);
        let _ = state.update_navigation(Message::SearchScopeToggled);
        assert_eq!(state.nav.search_scope, SearchScope::Both);
        let _ = state.update_navigation(Message::SearchScopeToggled);
        assert_eq!(state.nav.search_scope, SearchScope::Titles);
    }

    #[test]
    fn a_completed_content_search_feeds_visible_matches_for_its_own_query() {
        let mut state = folder_state();
        let readme = PathBuf::from("/notes/readme.md");
        let Mode::Folder { files, query, .. } = &mut state.mode else {
            unreachable!()
        };
        *files = vec![readme.clone()];
        *query = "zephyr".to_string();
        state.nav.search_scope = SearchScope::Content;
        let generation = state.nav.content_search_generation;
        let _ = state.update_navigation(Message::ContentSearchCompleted(
            generation,
            "zephyr".to_string(),
            vec![readme.clone()],
        ));
        let Mode::Folder {
            root, files, query, ..
        } = &state.mode
        else {
            unreachable!()
        };
        assert_eq!(state.visible_matches(root, files, query), vec![&readme]);
    }

    #[test]
    fn content_highlight_marks_the_query_in_a_file_the_content_scan_matched() {
        let mut state = folder_state();
        let readme = PathBuf::from("/notes/readme.md");
        state.nav.search_scope = SearchScope::Content;
        state.nav.content_query = "zephyr".to_string();
        state.nav.content_matches = vec![readme.clone()];
        assert_eq!(state.content_highlight(&readme, "zephyr"), "zephyr");
    }

    #[test]
    fn content_highlight_is_empty_for_a_file_the_content_scan_did_not_match() {
        let mut state = folder_state();
        let other = PathBuf::from("/notes/other.md");
        state.nav.search_scope = SearchScope::Content;
        state.nav.content_query = "zephyr".to_string();
        state.nav.content_matches = vec![PathBuf::from("/notes/readme.md")];
        assert_eq!(state.content_highlight(&other, "zephyr"), "");
    }

    #[test]
    fn content_highlight_is_empty_while_the_scan_for_a_later_keystroke_is_still_in_flight() {
        let mut state = folder_state();
        let readme = PathBuf::from("/notes/readme.md");
        state.nav.search_scope = SearchScope::Content;
        // The cache still answers the previous query; a newer keystroke must not borrow it.
        state.nav.content_query = "zeph".to_string();
        state.nav.content_matches = vec![readme.clone()];
        assert_eq!(state.content_highlight(&readme, "zephyr"), "");
    }

    #[test]
    fn content_highlight_defers_to_the_open_find_bar_when_it_is_visible() {
        let mut state = folder_state();
        let readme = PathBuf::from("/notes/readme.md");
        state.nav.search_scope = SearchScope::Content;
        state.nav.content_query = "zephyr".to_string();
        state.nav.content_matches = vec![readme.clone()];
        state.find.visible = true;
        assert_eq!(state.content_highlight(&readme, "zephyr"), "");
    }

    #[test]
    fn content_highlight_is_empty_in_title_only_scope() {
        let mut state = folder_state();
        let readme = PathBuf::from("/notes/readme.md");
        state.nav.content_query = "zephyr".to_string();
        state.nav.content_matches = vec![readme.clone()];
        assert_eq!(state.content_highlight(&readme, "zephyr"), "");
    }

    #[test]
    fn both_scope_unions_title_and_content_matches_without_duplicates() {
        let mut state = folder_state();
        let by_title = PathBuf::from("/notes/zephyr.md");
        let by_content = PathBuf::from("/notes/other.md");
        let by_both = PathBuf::from("/notes/zephyr-notes.md");
        let Mode::Folder { files, query, .. } = &mut state.mode else {
            unreachable!()
        };
        *files = vec![by_title.clone(), by_content.clone(), by_both.clone()];
        *query = "zephyr".to_string();
        state.nav.search_scope = SearchScope::Both;
        let generation = state.nav.content_search_generation;
        let _ = state.update_navigation(Message::ContentSearchCompleted(
            generation,
            "zephyr".to_string(),
            vec![by_content.clone(), by_both.clone()],
        ));
        let Mode::Folder {
            root, files, query, ..
        } = &state.mode
        else {
            unreachable!()
        };
        let matches = state.visible_matches(root, files, query);
        assert_eq!(matches.len(), 3);
        assert!(matches.contains(&&by_title));
        assert!(matches.contains(&&by_content));
        assert!(matches.contains(&&by_both));
    }

    #[test]
    fn a_stale_content_search_result_is_dropped() {
        let mut state = folder_state();
        state.nav.search_scope = SearchScope::Content;
        // A newer query (and so a newer generation) started after this result's scan did.
        state.nav.content_search_generation = 5;
        let _ = state.update_navigation(Message::ContentSearchCompleted(
            4,
            "old".to_string(),
            vec![PathBuf::from("/notes/stale.md")],
        ));
        assert!(state.nav.content_matches.is_empty());
        assert_ne!(state.nav.content_query, "old");
    }

    #[test]
    fn content_scope_shows_no_matches_until_the_search_for_the_current_query_completes() {
        let mut state = folder_state();
        let Mode::Folder { files, query, .. } = &mut state.mode else {
            unreachable!()
        };
        *files = vec![PathBuf::from("/notes/a.md")];
        *query = "zephyr".to_string();
        state.nav.search_scope = SearchScope::Content;
        // No ContentSearchCompleted has landed yet for "zephyr": results must not be empty-means-
        // everything (which would flash every file as a match while the real scan is in flight).
        let Mode::Folder {
            root, files, query, ..
        } = &state.mode
        else {
            unreachable!()
        };
        assert!(state.visible_matches(root, files, query).is_empty());
    }

    #[test]
    fn the_clear_button_empties_the_query_without_changing_the_active_panel() {
        let mut state = folder_state();
        let _ = state.update_navigation(Message::SearchChanged("abc".into()));
        state.gutters.reveal(GutterSide::Right);
        let _ = state.update_navigation(Message::SearchCleared);
        let Mode::Folder { query, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert!(query.is_empty());
        assert_eq!(state.gutters.active, GutterSide::Right);
    }

    #[test]
    fn arrow_keys_onto_a_folder_also_blank_the_stale_preview() {
        let dir = crate::testutil::scratch_dir("navigation");
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        let open_file = dir.path().join("open.md");
        std::fs::write(&open_file, "hello").unwrap();
        std::fs::write(sub.join("other.md"), "hi").unwrap();
        let doc = crate::domain::document::Document::open(open_file.clone()).unwrap();
        let mut state = folder_state();
        state.mode = Mode::Folder {
            root: dir.path().to_path_buf(),
            files: vec![open_file, sub.join("other.md")],
            query: String::new(),
            selected: Some(doc),
        };
        state.nav.loading = true;
        // Folders list before files, so moving back from the open file lands on "sub".
        let _ = state.move_nav_selection(-1);
        let Mode::Folder { selected, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert!(selected.is_none());
        assert!(
            !state.nav.loading,
            "a stale load for the old file must not land a loading spinner later"
        );
    }

    fn two_folder_state() -> State {
        let mut state = folder_state();
        state.mode = Mode::Folder {
            root: PathBuf::from("/notes"),
            files: vec![
                PathBuf::from("/notes/a/one.md"),
                PathBuf::from("/notes/b/two.md"),
            ],
            query: String::new(),
            selected: None,
        };
        state
    }

    #[test]
    fn arrow_keys_step_through_files_only_in_list_layout() {
        // Tree layout: the first row down is the collapsed folder "a".
        let mut tree = two_folder_state();
        let _ = tree.move_nav_selection(1);
        assert_eq!(tree.nav.cursor, Some(PathBuf::from("/notes/a")));

        // List layout: no folder rows, so the first row is the first file, then the next.
        let mut list = two_folder_state();
        let _ = list.update_navigation(Message::SetNavLayout(NavLayout::List));
        let _ = list.move_nav_selection(1);
        assert_eq!(list.nav.cursor, Some(PathBuf::from("/notes/a/one.md")));
        let _ = list.move_nav_selection(1);
        assert_eq!(list.nav.cursor, Some(PathBuf::from("/notes/b/two.md")));
    }

    #[test]
    fn switching_to_list_drops_a_cursor_left_on_a_folder() {
        let mut state = two_folder_state();
        state.nav.cursor = Some(PathBuf::from("/notes/a"));
        let _ = state.update_navigation(Message::SetNavLayout(NavLayout::List));
        assert_eq!(state.nav.cursor, None);

        let mut on_file = two_folder_state();
        on_file.nav.cursor = Some(PathBuf::from("/notes/a/one.md"));
        let _ = on_file.update_navigation(Message::SetNavLayout(NavLayout::List));
        assert_eq!(on_file.nav.cursor, Some(PathBuf::from("/notes/a/one.md")));
    }

    #[test]
    fn selecting_a_folder_blanks_the_stale_preview() {
        let dir = crate::testutil::scratch_dir("navigation");
        let file = dir.path().join("a.md");
        std::fs::write(&file, "hello").unwrap();
        let doc = crate::domain::document::Document::open(file).unwrap();
        let mut state = folder_state();
        let Mode::Folder { selected, .. } = &mut state.mode else {
            panic!("folder mode");
        };
        *selected = Some(doc);
        let _ = state.update_navigation(Message::ToggleFolder(PathBuf::from("/notes/sub")));
        let Mode::Folder { selected, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert!(selected.is_none());
    }

    #[test]
    fn folder_click_waits_for_dirty_edit_and_cancel_keeps_document() {
        let dir = crate::testutil::scratch_dir("folder-dirty-click");
        let file = dir.join("a.md");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(&file, "hello").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![file.clone(), sub.join("b.md")],
            query: String::new(),
            selected: Some(crate::domain::document::Document::open(file.clone()).unwrap()),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Move(Motion::DocumentEnd)));
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        let _ = state.update(Message::ToggleFolder(sub.clone()));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert!(state.nav.expanded.is_empty());
        assert!(state.current_document().is_some());
        let _ = state.update(Message::CancelDiscardEdit);
        assert!(state.editing && state.edit.as_ref().unwrap().is_dirty());
        assert_eq!(state.current_document().unwrap().path, file);
        let _ = state.update(Message::ToggleFolder(sub.clone()));
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert!(state.nav.expanded.contains(&sub));
        assert!(state.current_document().is_none());
        assert!(state.edit.is_none());
    }

    #[test]
    fn arrow_onto_folder_waits_for_dirty_edit_resolution() {
        let dir = crate::testutil::scratch_dir("folder-dirty-arrow");
        let file = dir.join("a.md");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(&file, "hello").unwrap();
        std::fs::write(sub.join("b.md"), "other").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![file.clone(), sub.join("b.md")],
            query: String::new(),
            selected: Some(crate::domain::document::Document::open(file.clone()).unwrap()),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        let _ = state.move_nav_selection(-1);
        assert_eq!(state.current_document().unwrap().path, file);
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert_eq!(state.nav.cursor, None);
        let _ = state.update(Message::CancelDiscardEdit);
        assert!(state.edit.as_ref().unwrap().is_dirty());
        let _ = state.move_nav_selection(-1);
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert_eq!(state.nav.cursor, Some(sub));
        assert!(state.current_document().is_none());
    }

    #[test]
    fn clean_edit_session_can_select_folder_stats() {
        let dir = crate::testutil::scratch_dir("folder-clean-edit");
        let file = dir.join("a.md");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(&file, "hello").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![file.clone(), sub.join("b.md")],
            query: String::new(),
            selected: Some(crate::domain::document::Document::open(file).unwrap()),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::ToggleFolder(sub.clone()));
        assert!(state.menus.dialog.is_none());
        assert_eq!(state.nav.cursor, Some(sub));
        assert!(state.current_document().is_none());
        assert!(!state.editing);
        assert!(state.edit.is_none());
    }

    #[test]
    fn saving_before_folder_selection_replays_the_selection() {
        let dir = crate::testutil::scratch_dir("folder-save-before-select");
        let file = dir.join("a.md");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(&file, "hello").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![file.clone(), sub.join("b.md")],
            query: String::new(),
            selected: Some(crate::domain::document::Document::open(file.clone()).unwrap()),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        let text = state.edit.as_ref().unwrap().text();
        let _ = state.update(Message::ToggleFolder(sub.clone()));
        let _ = state.update(Message::SaveEdit);
        assert!(state.current_document().is_some());
        let _ = state.update(Message::EditSaved(
            file,
            text,
            crate::app::message::SavedDocument::ready(Ok(std::time::SystemTime::now())),
        ));
        assert!(state.nav.expanded.contains(&sub));
        assert_eq!(state.nav.cursor, Some(sub));
        assert!(state.current_document().is_none());
        assert!(state.nav.pending_discard.is_none());
    }

    #[test]
    fn recent_arrows_walk_the_current_workspace_before_other_workspaces() {
        use crate::domain::recent::RecentItem;
        let mut state = folder_state(); // root: "/notes"
        // Stored newest-first with "elsewhere" on top, so the raw storage order would visit it
        // first; the panel always shows the current workspace's own group first (STORY-069 F7),
        // and the arrow keys must walk that same order, not the raw one.
        state.recents = vec![
            RecentItem::file("/elsewhere/b.md".into(), "/elsewhere".into()),
            RecentItem::file("/notes/a.md".into(), "/notes".into()),
        ];
        let _ = state.move_recent_selection(1);
        assert_eq!(
            state.nav.recent_cursor,
            Some(PathBuf::from("/notes/a.md")),
            "the current workspace's entry comes first"
        );
        let _ = state.move_recent_selection(1);
        assert_eq!(
            state.nav.recent_cursor,
            Some(PathBuf::from("/elsewhere/b.md"))
        );
        // Clamped at the far end, same as Files' own arrow behavior.
        let _ = state.move_recent_selection(1);
        assert_eq!(
            state.nav.recent_cursor,
            Some(PathBuf::from("/elsewhere/b.md"))
        );
    }
}
