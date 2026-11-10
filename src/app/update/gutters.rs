// SPDX-License-Identifier: GPL-3.0-or-later
//! Side gutters: visibility, tabs, and resizing.

use crate::app::{Message, State};
use crate::gutter::{GutterSide, ResizeDrag, resize};
use iced::Task;

impl State {
    pub(crate) fn update_gutters(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleSidebar => {
                let active =
                    self.gutters.sidebar_visible && self.gutters.active == GutterSide::Left;
                self.gutters.sidebar_visible = !active;
                if self.gutters.sidebar_visible {
                    self.gutters.active = GutterSide::Left;
                }
                Task::none()
            }
            Message::SelectRightTab(tab) => {
                self.gutters.right_tab = tab;
                self.gutters.inspector_visible = true;
                self.gutters.active = GutterSide::Right;
                Task::none()
            }
            Message::ToggleRightGutter(showing) => {
                self.gutters.inspector_visible = !showing;
                self.gutters.active = GutterSide::Right;
                Task::none()
            }
            Message::ResizeDragStart(side, origin_x, window_width, both_visible) => {
                let initial_width = match side {
                    GutterSide::Left => self.gutters.sidebar_width,
                    GutterSide::Right => self.gutters.right_width,
                };
                let other = both_visible.then_some(match side {
                    GutterSide::Left => self.gutters.right_width,
                    GutterSide::Right => self.gutters.sidebar_width,
                });
                self.gutters.drag = Some(ResizeDrag {
                    side,
                    origin_x,
                    initial_width,
                    max_width: resize::feasible_max(window_width, other),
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
                    match drag.side {
                        GutterSide::Left => self.gutters.sidebar_width = width,
                        GutterSide::Right => self.gutters.right_width = width,
                    }
                }
                Task::none()
            }
            Message::SidebarDragEnd => {
                if let Some(drag) = self.gutters.drag.take() {
                    match drag.side {
                        GutterSide::Left => {
                            self.gutters.sidebar_width =
                                resize::settle(self.gutters.sidebar_width, drag.max_width)
                        }
                        GutterSide::Right => {
                            self.gutters.right_width =
                                resize::settle(self.gutters.right_width, drag.max_width)
                        }
                    }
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
