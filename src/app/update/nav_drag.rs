// SPDX-License-Identifier: GPL-3.0-or-later
//! The press-to-drag state machine for nav drag-and-drop (STORY-074.02): a press watched for the
//! drag threshold, promoted to a drag, hovering a filtered set of legal destinations, ending in a
//! drop or a cancel. No filesystem effect yet — `STORY-074.03` wires `NavDropped` to
//! `domain::create::move_item`/`copy_item`.

use crate::app::{Message, NavDrag, NavPress, State};
use iced::Task;

impl State {
    pub(crate) fn update_nav_drag(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NavPressStarted(source, origin) => {
                if self.nav.press.is_none() && self.nav.drag.is_none() {
                    self.nav.press = Some(NavPress { source, origin });
                }
                Task::none()
            }
            Message::NavDragStarted => {
                if let Some(press) = self.nav.press.take() {
                    self.nav.drag = Some(NavDrag {
                        source: press.source,
                        hover: None,
                    });
                }
                Task::none()
            }
            Message::NavDragHover(target) => {
                if let Some(drag) = &mut self.nav.drag {
                    drag.hover = target;
                }
                Task::none()
            }
            Message::NavDropped { .. } | Message::NavDragCancelled => {
                self.nav.press = None;
                self.nav.drag = None;
                Task::none()
            }
            _ => unreachable!("nav-drag messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::{Message, State};

    #[test]
    fn a_press_is_recorded_and_a_second_one_is_ignored_while_it_stands() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::new(1.0, 1.0),
        ));
        assert_eq!(
            state.nav.press.as_ref().map(|p| p.source.clone()),
            Some("/notes/a.md".into())
        );

        let _ = state.update(Message::NavPressStarted(
            "/notes/b.md".into(),
            iced::Point::new(2.0, 2.0),
        ));
        assert_eq!(
            state.nav.press.as_ref().map(|p| p.source.clone()),
            Some("/notes/a.md".into()),
            "a press already underway is not replaced by another row's"
        );
    }

    #[test]
    fn crossing_the_threshold_promotes_the_press_into_a_drag() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        assert!(state.nav.press.is_none());
        assert_eq!(
            state.nav.drag.as_ref().map(|d| d.source.clone()),
            Some("/notes/a.md".into())
        );
        assert_eq!(state.nav.drag.as_ref().and_then(|d| d.hover.clone()), None);
    }

    #[test]
    fn hovering_a_legal_target_records_it_as_the_drag_s_destination() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        assert_eq!(
            state.nav.drag.as_ref().and_then(|d| d.hover.clone()),
            Some("/notes/sub".into())
        );
    }

    #[test]
    fn hovering_an_invalid_target_clears_a_previous_hover() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        let _ = state.update(Message::NavDragHover(None));
        assert_eq!(state.nav.drag.as_ref().and_then(|d| d.hover.clone()), None);
    }

    #[test]
    fn dropping_or_cancelling_clears_the_press_and_the_drag() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDropped {
            source: "/notes/a.md".into(),
            destination: "/notes/sub".into(),
            copy: false,
        });
        assert!(state.nav.press.is_none());
        assert!(state.nav.drag.is_none());

        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragCancelled);
        assert!(state.nav.press.is_none());
        assert!(state.nav.drag.is_none());
    }
}
