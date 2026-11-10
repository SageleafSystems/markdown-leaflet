// SPDX-License-Identifier: GPL-3.0-or-later
//! The `iced` application: state, messages, transitions (`update`), and rendering (`view`).

use crate::gutter::resize;
use crate::ui::theme;

const SEARCH_INPUT: &str = "folder-search";
const FIND_INPUT: &str = "document-find";
const RELOAD_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(600);
const FOLDER_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(3);
const NAV_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(160);
const ICON_SIZE: f32 = 16.0;
/// Multiplier for toolbar, navigation, menus, and panel text. Markdown content keeps its own scale.
const CHROME_FONT_SCALE: f32 = 1.12;
const fn chrome_size(base: f32) -> f32 {
    base * CHROME_FONT_SCALE
}

const SIDEBAR_WELL_MARGIN: f32 = resize::WELL_MARGIN;
const SIDEBAR_HANDLE_WIDTH: f32 = resize::TARGET_WIDTH;

mod message;
mod state;
mod subscription;
mod update;
mod view;

pub(crate) use message::*;
pub(crate) use state::*;

pub fn run() -> iced::Result {
    iced::application(State::new, State::update, State::view)
        .title(State::title)
        .theme(|state: &State| theme::theme(state.appearance))
        .subscription(State::subscription)
        .run()
}
