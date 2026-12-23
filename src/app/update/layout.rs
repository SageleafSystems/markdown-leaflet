// SPDX-License-Identifier: GPL-3.0-or-later
//! Window geometry: tracks the viewport and keeps in-flight drags within budget.

use crate::app::{Message, ReadingLayout, State};
use crate::gutter::{GutterSide, LeftTab};
use iced::Task;

impl State {
    pub(crate) fn update_layout(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleReadingLayout => {
                if let Some(saved) = self.reading_layout.take() {
                    self.gutters.sidebar_visible = saved.left;
                    self.gutters.inspector_visible = saved.right;
                    self.gutters.left_tab = saved.left_tab;
                } else {
                    let saved = ReadingLayout {
                        left: self.gutters.sidebar_visible,
                        right: self.gutters.inspector_visible,
                        minimap: self.minimap_visible(),
                        left_tab: self.gutters.left_tab,
                    };
                    self.reading_layout = Some(saved);
                    self.gutters.sidebar_visible = !saved.left && !saved.right && !saved.minimap;
                    self.gutters.inspector_visible = false;
                    if self.gutters.sidebar_visible {
                        self.gutters.left_tab = LeftTab::Files;
                        self.gutters.active = GutterSide::Left;
                    }
                }
                self.gutters.snap_slides();
                self.measure_preview_soon()
            }
            Message::ToggleFullscreen => iced::window::oldest()
                .and_then(|id| iced::window::mode(id).map(move |mode| Some((id, mode))))
                .map(Message::WindowModeRead),
            Message::WindowModeRead(Some((id, mode))) => {
                self.fullscreen = mode != iced::window::Mode::Fullscreen;
                let next = if self.fullscreen {
                    iced::window::Mode::Fullscreen
                } else {
                    iced::window::Mode::Windowed
                };
                iced::window::set_mode(id, next)
            }
            Message::WindowModeRead(None) => Task::none(),
            Message::WindowResized(size) => {
                let had_dialog = self.active_dialog().is_some();
                self.viewport = self.viewport.resized(size.width).with_height(size.height);
                self.menus.context = None;
                // A window edge being dragged must never wait on a slide.
                self.gutters.snap_slides();
                if let Some(side) = self.gutters.drag.map(|drag| drag.side) {
                    let max_width = self.layout_plan().drag_max(side);
                    if let Some(drag) = &mut self.gutters.drag {
                        drag.max_width = max_width;
                    }
                }
                let measure = self.measure_preview_soon();
                // Narrowing can move an inline name field into a dialog, which must be focused.
                if !had_dialog && self.active_dialog().is_some() {
                    Task::batch([measure, self.sync_dialog_focus()])
                } else {
                    measure
                }
            }
            _ => unreachable!("layout messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gutter::{GutterSide, ResizeDrag};

    #[test]
    fn resizing_updates_the_viewport() {
        let mut state = State::blank();
        let _ = state.update_layout(Message::WindowResized(iced::Size::new(640.0, 480.0)));
        assert_eq!(state.viewport.width, 640.0);
    }

    #[test]
    fn resizing_ends_a_running_slide() {
        let mut state = State::blank();
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Left));
        assert!(state.gutters.is_animating());
        let _ = state.update_layout(Message::WindowResized(iced::Size::new(900.0, 600.0)));
        assert!(!state.gutters.is_animating());
    }

    #[test]
    fn resizing_during_a_drag_refreshes_its_budget() {
        let mut state = State::blank();
        state.gutters.drag = Some(ResizeDrag {
            side: GutterSide::Left,
            origin_x: 0.0,
            initial_width: 260.0,
            max_width: 480.0,
        });
        let _ = state.update_layout(Message::WindowResized(iced::Size::new(800.0, 600.0)));
        assert_eq!(state.gutters.drag.map(|d| d.max_width), Some(364.0));
    }

    #[test]
    fn reading_layout_restores_each_panel_and_leaves_minimap_setting_alone() {
        let mut state = State::blank();
        state.gutters.sidebar_visible = true;
        state.gutters.inspector_visible = true;
        state.gutters.left_tab = LeftTab::Recent;
        state.config.preview.minimap = true;

        let _ = state.update_layout(Message::ToggleReadingLayout);
        assert!(!state.gutters.sidebar_visible);
        assert!(!state.gutters.inspector_visible);
        assert!(state.reading_layout.is_some());
        assert!(state.config.preview.minimap);

        let _ = state.update_layout(Message::ToggleReadingLayout);
        assert!(state.gutters.sidebar_visible);
        assert!(state.gutters.inspector_visible);
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert!(state.config.preview.minimap);
        assert!(state.reading_layout.is_none());
    }

    #[test]
    fn enter_from_an_empty_layout_opens_files_then_restores_empty_layout() {
        let mut state = State::blank();
        state.gutters.sidebar_visible = false;
        state.gutters.inspector_visible = false;
        state.gutters.left_tab = LeftTab::Recent;
        state.config.preview.minimap = true;

        let _ = state.update_layout(Message::ToggleReadingLayout);
        assert!(state.gutters.sidebar_visible);
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        let _ = state.update_layout(Message::ToggleReadingLayout);
        assert!(!state.gutters.sidebar_visible);
        assert!(!state.gutters.inspector_visible);
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert!(state.config.preview.minimap);
    }
}
