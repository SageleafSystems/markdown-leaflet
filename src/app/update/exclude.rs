// SPDX-License-Identifier: GPL-3.0-or-later
//! The excluded file/folder patterns dialog (issue #125): add, remove, and persist
//! `Config::exclude`, then rescan under the new rules.

use crate::app::{Dialog, ErrorNotice, Message, State};
use crate::config::Config;
use iced::Task;

impl State {
    pub(crate) fn update_exclude(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenExcludeDialog => {
                self.menus.exclude_input.clear();
                self.open_dialog(Dialog::ExcludePatterns);
                Task::none()
            }
            Message::ExcludeInputChanged(value) => {
                self.menus.exclude_input = value;
                Task::none()
            }
            Message::AddExcludePattern => {
                let pattern = self.menus.exclude_input.trim().to_string();
                let task = self.add_exclude_pattern(pattern);
                self.menus.exclude_input.clear();
                task
            }
            Message::AddExcludePreset(pattern) => self.add_exclude_pattern(pattern),
            Message::RemoveExcludePattern(pattern) => {
                let patterns: Vec<String> = self
                    .config
                    .exclude
                    .iter()
                    .filter(|existing| **existing != pattern)
                    .cloned()
                    .collect();
                self.apply_exclude(patterns)
            }
            _ => unreachable!("exclude messages are routed by State::update"),
        }
    }

    /// Adds `pattern` to `Config::exclude` unless it is blank or already there.
    fn add_exclude_pattern(&mut self, pattern: String) -> Task<Message> {
        if pattern.is_empty() || self.config.exclude.contains(&pattern) {
            return Task::none();
        }
        let mut patterns = self.config.exclude.clone();
        patterns.push(pattern);
        self.apply_exclude(patterns)
    }

    /// Persists `patterns` as `Config::exclude` and rescans under the new rules; a scan already
    /// running used the old ones (same approach as `Message::ToggleShowTextFiles`).
    fn apply_exclude(&mut self, patterns: Vec<String>) -> Task<Message> {
        match Config::save_exclude(&patterns) {
            Ok(()) => {
                self.config.exclude = patterns;
                self.error = None;
            }
            Err(error) => {
                self.error = Some(ErrorNotice::new(error, None));
                return Task::none();
            }
        }
        self.nav.scan_in_flight = false;
        self.folder_poll()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mode;
    use std::path::PathBuf;

    fn folder_state() -> State {
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: PathBuf::from("/notes"),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        // These tests exercise add/remove on their own terms; the config's own default presets
        // (now non-empty, Config::default) would just be noise here.
        state.config.exclude.clear();
        state
    }

    #[test]
    fn opening_the_dialog_clears_a_leftover_input_and_shows_it() {
        let mut state = folder_state();
        state.menus.exclude_input = "leftover".to_string();
        let _ = state.update(Message::OpenExcludeDialog);
        assert!(state.menus.exclude_input.is_empty());
        assert_eq!(state.menus.dialog, Some(Dialog::ExcludePatterns));
    }

    #[test]
    fn adding_a_pattern_appends_it_once_and_clears_the_input() {
        let mut state = folder_state();
        let _ = state.update(Message::ExcludeInputChanged("secret-stuff".to_string()));
        let _ = state.update(Message::AddExcludePattern);
        assert_eq!(state.config.exclude, vec!["secret-stuff".to_string()]);
        assert!(state.menus.exclude_input.is_empty());
        // Adding the same pattern again is a no-op, not a duplicate.
        let _ = state.update(Message::ExcludeInputChanged("secret-stuff".to_string()));
        let _ = state.update(Message::AddExcludePattern);
        assert_eq!(state.config.exclude, vec!["secret-stuff".to_string()]);
    }

    #[test]
    fn blank_input_adds_nothing() {
        let mut state = folder_state();
        let _ = state.update(Message::ExcludeInputChanged("   ".to_string()));
        let _ = state.update(Message::AddExcludePattern);
        assert!(state.config.exclude.is_empty());
    }

    #[test]
    fn a_preset_chip_adds_directly_without_touching_the_input_field() {
        let mut state = folder_state();
        state.menus.exclude_input = "leftover".to_string();
        let _ = state.update(Message::AddExcludePreset("node_modules".to_string()));
        assert_eq!(state.config.exclude, vec!["node_modules".to_string()]);
        assert_eq!(state.menus.exclude_input, "leftover");
        // Adding the same preset twice is still a no-op.
        let _ = state.update(Message::AddExcludePreset("node_modules".to_string()));
        assert_eq!(state.config.exclude, vec!["node_modules".to_string()]);
    }

    #[test]
    fn removing_a_pattern_drops_only_that_one() {
        let mut state = folder_state();
        state.config.exclude = vec!["a".to_string(), "b".to_string()];
        let _ = state.update(Message::RemoveExcludePattern("a".to_string()));
        assert_eq!(state.config.exclude, vec!["b".to_string()]);
    }
}
