// SPDX-License-Identifier: GPL-3.0-or-later
//! The `iced` application: state, messages, transitions (`update`), and rendering (`view`).

use crate::layout::budget;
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

const SIDEBAR_WELL_MARGIN: f32 = budget::WELL_MARGIN;
const SIDEBAR_HANDLE_WIDTH: f32 = budget::TARGET_WIDTH;

mod message;
mod state;
mod subscription;
mod update;
mod view;

pub(crate) use message::*;
pub(crate) use state::*;

pub fn run() -> iced::Result {
    let icon = app_icon();

    iced::application(boot, State::update, State::view)
        .title(State::title)
        .theme(|state: &State| theme::theme(state.appearance))
        .subscription(State::subscription)
        .window(iced::window::Settings {
            icon: Some(icon),
            ..Default::default()
        })
        .run()
}

/// Builds the initial state and asks the window for its size, which `iced`
/// does not report until the first resize.
fn boot() -> (State, iced::Task<Message>) {
    (
        State::new(),
        iced::window::oldest()
            .and_then(iced::window::size)
            .map(Message::WindowResized),
    )
}

fn app_icon() -> iced::window::Icon {
    let png = include_bytes!("../../assets/brand/markdown-preview-icon.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder
        .read_info()
        .expect("embedded app icon should decode");
    let mut pixels = vec![0; reader.output_buffer_size()];
    let frame = reader
        .next_frame(&mut pixels)
        .expect("embedded app icon should have a frame");
    assert_eq!(frame.color_type, png::ColorType::Rgba);
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);
    iced::window::icon::from_rgba(
        pixels[..frame.buffer_size()].to_vec(),
        frame.width,
        frame.height,
    )
    .expect("embedded app icon should contain valid RGBA pixels")
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_app_icon_decodes() {
        let (pixels, size) = super::app_icon().into_raw();
        assert_eq!((size.width, size.height), (1024, 1024));
        assert_eq!(pixels.len(), 1024 * 1024 * 4);
    }
}
