// SPDX-License-Identifier: GPL-3.0-or-later
//! Transient toasts (issue #43). Pushing one is a plain `State::notify` call from
//! wherever has news to report; this module only handles dismissing one.

use crate::app::{Message, State, ToastTextField};
use iced::Task;
use iced::widget::text_editor;

impl State {
    pub(crate) fn update_notifications(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::DismissNotification(id) => {
                self.notifications
                    .retain(|notification| notification.id != id);
                Task::none()
            }
            Message::ToastTextAction(id, field, action) => {
                // Read-only: every action but an edit (click, drag, select-all, copy, …) still
                // applies, so selecting and copying works; a real edit is the one thing a toast's
                // own text must never accept (issue #126).
                if matches!(action, text_editor::Action::Edit(_)) {
                    return Task::none();
                }
                if let Some(notification) = self.notifications.iter_mut().find(|n| n.id == id) {
                    let content = match field {
                        ToastTextField::Title => Some(&mut notification.title_text),
                        ToastTextField::Detail => notification.detail_text.as_mut(),
                    };
                    if let Some(content) = content {
                        content.perform(action);
                    }
                }
                Task::none()
            }
            _ => unreachable!("notification messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::{Message, NotificationKind, State};

    #[test]
    fn notify_assigns_increasing_ids_and_dismiss_removes_only_that_one() {
        let mut state = State::blank();
        state.notify(NotificationKind::Info, "Theme reloaded.", Vec::new());
        state.notify(
            NotificationKind::Success,
            "Saved.",
            vec![("Undo", Message::DismissError)],
        );
        assert_eq!(state.notifications.len(), 2);
        assert_eq!(state.notifications[0].id, 1);
        assert_eq!(state.notifications[1].id, 2);

        let _ = state.update(Message::DismissNotification(1));
        assert_eq!(state.notifications.len(), 1);
        assert_eq!(state.notifications[0].id, 2);
    }

    #[test]
    fn notify_detail_sets_both_the_title_and_the_detail_text() {
        let mut state = State::blank();
        state.notify_detail(NotificationKind::Warning, "Title", "Some detail.");
        assert_eq!(state.notifications[0].title_text.text(), "Title");
        assert_eq!(
            state.notifications[0]
                .detail_text
                .as_ref()
                .map(iced::widget::text_editor::Content::text),
            Some("Some detail.".to_string())
        );
    }

    #[test]
    fn toast_text_accepts_selection_but_refuses_an_edit() {
        use crate::app::ToastTextField;
        use iced::widget::text_editor::{Action, Edit, Motion};

        let mut state = State::blank();
        state.notify(NotificationKind::Info, "Copy me", Vec::new());
        let id = state.notifications[0].id;

        let _ = state.update(Message::ToastTextAction(
            id,
            ToastTextField::Title,
            Action::Select(Motion::DocumentEnd),
        ));
        assert_eq!(
            state.notifications[0].title_text.selection(),
            Some("Copy me".to_string())
        );

        let _ = state.update(Message::ToastTextAction(
            id,
            ToastTextField::Title,
            Action::Edit(Edit::Insert('!')),
        ));
        assert_eq!(state.notifications[0].title_text.text(), "Copy me");
    }

    #[test]
    fn a_toast_can_carry_several_action_buttons() {
        let mut state = State::blank();
        state.notify(
            NotificationKind::Warning,
            "Replace existing file?",
            vec![
                ("Keep Both", Message::DismissError),
                ("Replace", Message::DismissError),
                ("Cancel", Message::DismissError),
            ],
        );
        assert_eq!(state.notifications[0].actions.len(), 3);
        assert_eq!(state.notifications[0].actions[1].0, "Replace");
    }
}
