// SPDX-License-Identifier: GPL-3.0-or-later
//! Side gutters: visibility, tabs, and resizing.

use crate::app::{Message, State};
use crate::gutter::{GutterSide, ResizeDrag, resize};
use iced::Task;

impl State {
    pub(crate) fn update_gutters(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePanel(side) => {
                let plan = self.layout_plan();
                if plan.shows(side) {
                    self.gutters.close(side);
                    // The other gutter may be open but squeezed out of the window. Closing
                    // the one in view must not make it pop up in its place.
                    if !plan.shows(side.other()) {
                        self.gutters.close(side.other());
                    }
                } else {
                    self.gutters.reveal(side);
                }
                Task::none()
            }
            Message::SelectRightTab(tab) => {
                self.gutters.right_tab = tab;
                self.gutters.reveal(GutterSide::Right);
                Task::none()
            }
            Message::ResizeDragStart(side, origin_x) => {
                self.gutters.drag = Some(ResizeDrag {
                    side,
                    origin_x,
                    initial_width: self.gutters.width(side),
                    max_width: self.layout_plan().drag_max(side),
                });
                self.gutters.set_cue(side, true);
                Task::none()
            }
            Message::SidebarDragged(cursor_x) => {
                if let Some(drag) = self.gutters.drag {
                    let direction = if drag.side == GutterSide::Left {
                        1.0
                    } else {
                        -1.0
                    };
                    let width = resize::drag_width(
                        drag.initial_width,
                        drag.origin_x,
                        cursor_x,
                        direction,
                        drag.max_width,
                    );
                    self.gutters.set_width(drag.side, width);
                }
                Task::none()
            }
            Message::SidebarDragEnd => {
                if let Some(drag) = self.gutters.drag.take() {
                    let settled = resize::settle(self.gutters.width(drag.side), drag.max_width);
                    self.gutters.set_width(drag.side, settled);
                }
                for side in [GutterSide::Left, GutterSide::Right] {
                    self.gutters
                        .set_cue(side, self.gutters.hovered == Some(side));
                }
                Task::none()
            }
            Message::ResizeZoneEntered(side) => {
                self.gutters.hovered = Some(side);
                self.gutters.set_cue(side, true);
                Task::none()
            }
            Message::ResizeZoneExited(side) => {
                if self.gutters.hovered == Some(side) {
                    self.gutters.hovered = None;
                }
                self.gutters.set_cue(
                    side,
                    self.gutters.drag.is_some_and(|drag| drag.side == side),
                );
                Task::none()
            }
            Message::ResizeFadeTick => {
                self.gutters.advance_cues();
                Task::none()
            }
            _ => unreachable!("gutters messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Viewport;

    fn state(width: f32, active: GutterSide) -> State {
        let mut state = State::blank();
        state.viewport = Viewport::new(width);
        state.gutters.sidebar_visible = true;
        state.gutters.inspector_visible = true;
        state.gutters.active = active;
        state
    }

    #[test]
    fn hiding_files_in_a_wide_window_works_when_the_right_gutter_is_active() {
        let mut state = state(1400.0, GutterSide::Right);
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Left));
        assert!(!state.gutters.sidebar_visible);
        assert!(state.gutters.inspector_visible);
    }

    #[test]
    fn toggling_a_panel_hidden_by_the_medium_layout_reveals_it() {
        let mut state = state(900.0, GutterSide::Right);
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Left));
        assert!(state.gutters.sidebar_visible);
        assert_eq!(state.gutters.active, GutterSide::Left);
        assert!(state.layout_plan().shows(GutterSide::Left));
        assert!(!state.layout_plan().shows(GutterSide::Right));
    }

    #[test]
    fn closing_the_shown_panel_does_not_pop_open_the_one_squeezed_out() {
        for shown in [GutterSide::Left, GutterSide::Right] {
            let mut state = state(900.0, shown);
            let _ = state.update_gutters(Message::TogglePanel(shown));
            let plan = state.layout_plan();
            assert!(
                !plan.shows(GutterSide::Left) && !plan.shows(GutterSide::Right),
                "closing {shown:?} should leave nothing showing"
            );
        }
    }

    #[test]
    fn closing_a_panel_keeps_a_second_one_that_is_still_shown() {
        let mut state = state(1400.0, GutterSide::Right);
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Right));
        assert!(state.layout_plan().shows(GutterSide::Left));
    }

    #[test]
    fn files_in_a_compact_window_toggle_as_a_strip_beside_the_right_overlay() {
        let mut state = state(600.0, GutterSide::Right);
        let plan = state.layout_plan();
        assert!(plan.shows(GutterSide::Left) && plan.shows(GutterSide::Right));
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Left));
        assert!(!state.layout_plan().shows(GutterSide::Left));
        assert!(state.layout_plan().shows(GutterSide::Right));
        let _ = state.update_gutters(Message::TogglePanel(GutterSide::Left));
        assert!(state.layout_plan().shows(GutterSide::Left));
    }

    #[test]
    fn drag_budget_comes_from_the_stored_viewport() {
        let mut state = state(1120.0, GutterSide::Left);
        let _ = state.update_gutters(Message::ResizeDragStart(GutterSide::Right, 500.0));
        assert_eq!(state.gutters.drag.map(|d| d.max_width), Some(380.0));
    }
}
