// SPDX-License-Identifier: GPL-3.0-or-later
//! The in-memory editing buffer for Edit mode (issue #84): one open document's working text,
//! its dirty state against the last-saved snapshot, and a checkpoint-based undo/redo history.
//!
//! `iced::widget::text_editor::Content` (0.14) has no built-in undo/redo, so this module keeps
//! its own stack of text snapshots. Snapshots are taken at most once per `CHECKPOINT_GAP` of
//! typing, not per keystroke, so a normal sentence undoes in one step rather than one letter at
//! a time; undoing/redoing rebuilds the editor content from the snapshot, which resets the
//! cursor to the start — a known limitation of not having the widget's own history to restore
//! cursor/selection from.
//!
use crate::domain::document::parse_markdown;
use crate::domain::outline::OutlineEntry;
use iced::widget::markdown;
use iced::widget::text_editor;
use iced::widget::text_editor::{Action, Edit as TextEdit, Motion};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A formatting-toolbar button while editing (issue #84 follow-up): the Markdown syntax it
/// inserts around the selection, or at the start of the current line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownInsert {
    Bold,
    Italic,
    Code,
    Heading,
    BulletList,
    Quote,
    Link,
}

/// Checkpoints at most this often while typing continuously.
const CHECKPOINT_GAP: Duration = Duration::from_millis(500);

/// Bounds memory use on a long editing session; old checkpoints are dropped first.
const MAX_HISTORY: usize = 500;

pub struct EditSession {
    pub content: text_editor::Content,
    saved_text: String,
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    last_checkpoint_at: Option<Instant>,
    /// The buffer's text and its re-rendered Markdown, for showing in Preview while dirty
    /// (issue #84 §4.1); recomputed by `render` only when leaving Edit mode, not on every
    /// keystroke. `None` until the first time that happens, and also once `mark_saved` clears
    /// dirty (preview falls back to the document's own items, which now match). Keeping the
    /// snapshotted text alongside the items it was parsed from, rather than re-reading
    /// `self.text()` separately, is what lets `rendered()` hand back borrowed slices with no
    /// lifetime tied to a freshly allocated local in the caller.
    rendered: Option<(String, Vec<markdown::Item>, Vec<OutlineEntry>)>,
}

impl EditSession {
    /// Opens a session on `raw`, the document's current text: the buffer starts clean (nothing
    /// to undo, nothing unsaved) against this snapshot.
    pub fn new(raw: &str) -> Self {
        Self {
            content: text_editor::Content::with_text(raw),
            saved_text: raw.to_string(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_checkpoint_at: None,
            rendered: None,
        }
    }

    /// The buffer's current text.
    pub fn text(&self) -> String {
        self.content.text()
    }

    /// Whether the buffer differs from the last-saved snapshot. Computed by comparing text, not
    /// a revision counter, so undoing back to the saved text clears this even though history
    /// isn't empty.
    pub fn is_dirty(&self) -> bool {
        self.text() != self.saved_text
    }

    /// Records that `mtime` is now what's on disk and matches the current buffer text.
    pub fn mark_saved(&mut self, mtime_matches_current_text: bool) {
        if mtime_matches_current_text {
            self.saved_text = self.text();
            // The document's own items now match the buffer; the cached render is stale and
            // falling back to them is correct again.
            self.rendered = None;
        }
    }

    /// Re-parses the current buffer into render items and an outline, for showing the live
    /// buffer in Preview after leaving Edit mode on a dirty document (issue #84 §4.1). A no-op
    /// if the text hasn't changed since the last render — `view` can call this unconditionally
    /// whenever `ExitEdit` fires.
    pub fn render(&mut self) {
        if !self.is_dirty() {
            self.rendered = None;
            return;
        }
        let text = self.text();
        let (items, outline) = parse_markdown(&text);
        self.rendered = Some((text, items, outline));
    }

    /// The live buffer's text, render items, and outline, if `render` has been called since the
    /// last edit; `None` means the document's own items (unchanged, or not yet re-rendered)
    /// apply.
    pub fn rendered(&self) -> Option<(&str, &[markdown::Item], &[OutlineEntry])> {
        self.rendered
            .as_ref()
            .map(|(text, items, outline)| (text.as_str(), items.as_slice(), outline.as_slice()))
    }

    /// Applies an editor action, taking an undo checkpoint first when enough time has passed
    /// since the last one (or this is the first edit), and clearing the redo stack once a new,
    /// divergent edit happens.
    pub fn perform(&mut self, action: text_editor::Action, now: Instant) {
        if action.is_edit() {
            let due = self
                .last_checkpoint_at
                .is_none_or(|at| now.duration_since(at) >= CHECKPOINT_GAP);
            if due {
                self.checkpoint();
                self.last_checkpoint_at = Some(now);
            }
            self.redo_stack.clear();
        }
        self.content.perform(action);
    }

    /// Applies a formatting-toolbar button (issue #84 follow-up): wraps the current selection in
    /// Markdown syntax, or prefixes the current line, depending on `kind`.
    pub fn insert_markdown(&mut self, kind: MarkdownInsert, now: Instant) {
        match kind {
            MarkdownInsert::Bold => self.wrap_selection("**", "**", now),
            MarkdownInsert::Italic => self.wrap_selection("_", "_", now),
            MarkdownInsert::Code => self.wrap_selection("`", "`", now),
            MarkdownInsert::Heading => self.prefix_line("# ", now),
            MarkdownInsert::BulletList => self.prefix_line("- ", now),
            MarkdownInsert::Quote => self.prefix_line("> ", now),
            MarkdownInsert::Link => self.insert_link(now),
        }
    }

    /// Wraps the current selection in `before`/`after`; with nothing selected, inserts the pair
    /// and lands the caret between them so typing continues right where the markers meet.
    fn wrap_selection(&mut self, before: &str, after: &str, now: Instant) {
        let selected = self.content.selection();
        let replacement = format!("{before}{}{after}", selected.as_deref().unwrap_or(""));
        self.perform(Action::Edit(TextEdit::Paste(Arc::new(replacement))), now);
        if selected.is_none() {
            for _ in 0..after.chars().count() {
                self.perform(Action::Move(Motion::Left), now);
            }
        }
    }

    /// Inserts `prefix` at the start of the current line, moving the caret there first so a
    /// selection elsewhere in the line doesn't get replaced by it.
    fn prefix_line(&mut self, prefix: &str, now: Instant) {
        self.perform(Action::Move(Motion::Home), now);
        self.perform(
            Action::Edit(TextEdit::Paste(Arc::new(prefix.to_string()))),
            now,
        );
    }

    /// `[text](url)`, with the selection (if any) as the link text; either way, the pasted
    /// `url` placeholder ends up selected so typing the real address replaces it at once.
    fn insert_link(&mut self, now: Instant) {
        let selected = self.content.selection();
        let text = selected.as_deref().unwrap_or("link text");
        let replacement = format!("[{text}](url)");
        self.perform(Action::Edit(TextEdit::Paste(Arc::new(replacement))), now);
        for _ in 0.."url)".chars().count() {
            self.perform(Action::Move(Motion::Left), now);
        }
        for _ in 0.."url".chars().count() {
            self.perform(Action::Select(Motion::Right), now);
        }
    }

    fn checkpoint(&mut self) {
        self.undo_stack.push(self.text());
        if self.undo_stack.len() > MAX_HISTORY {
            self.undo_stack.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Restores the previous checkpoint, if any, moving the current text to the redo stack.
    pub fn undo(&mut self) {
        let Some(previous) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(self.text());
        self.content = text_editor::Content::with_text(&previous);
        self.last_checkpoint_at = None;
    }

    /// Re-applies the most recently undone checkpoint, if any.
    pub fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(self.text());
        self.content = text_editor::Content::with_text(&next);
        self.last_checkpoint_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text_editor::{Action, Edit, Motion};

    fn type_char(session: &mut EditSession, c: char, now: Instant) {
        session.content.perform(Action::Move(Motion::DocumentEnd));
        session.perform(Action::Edit(Edit::Insert(c)), now);
    }

    #[test]
    fn a_fresh_session_is_clean_and_has_no_history() {
        let session = EditSession::new("hello");
        assert!(!session.is_dirty());
        assert!(!session.can_undo());
        assert!(!session.can_redo());
    }

    #[test]
    fn typing_makes_the_session_dirty() {
        let mut session = EditSession::new("hello");
        type_char(&mut session, '!', Instant::now());
        assert!(session.is_dirty());
        assert_eq!(session.text(), "hello!");
    }

    #[test]
    fn undo_back_to_the_saved_text_clears_dirty_even_with_history_left() {
        let mut session = EditSession::new("hello");
        type_char(&mut session, '!', Instant::now());
        assert!(session.is_dirty());
        session.undo();
        assert_eq!(session.text(), "hello");
        assert!(!session.is_dirty(), "back at the saved text");
        assert!(session.can_redo());
    }

    #[test]
    fn redo_reapplies_an_undone_edit() {
        let mut session = EditSession::new("hello");
        type_char(&mut session, '!', Instant::now());
        session.undo();
        session.redo();
        assert_eq!(session.text(), "hello!");
        assert!(session.is_dirty());
    }

    #[test]
    fn a_new_edit_after_undo_clears_the_redo_stack() {
        let mut session = EditSession::new("hello");
        type_char(&mut session, '!', Instant::now());
        session.undo();
        type_char(&mut session, '?', Instant::now());
        assert!(!session.can_redo(), "diverged, so the old redo is gone");
    }

    #[test]
    fn rapid_edits_within_the_checkpoint_gap_share_one_undo_step() {
        let mut session = EditSession::new("");
        let now = Instant::now();
        type_char(&mut session, 'a', now);
        type_char(&mut session, 'b', now);
        type_char(&mut session, 'c', now);
        assert_eq!(session.text(), "abc");
        session.undo();
        assert_eq!(session.text(), "", "one checkpoint covers the whole burst");
    }

    #[test]
    fn edits_past_the_checkpoint_gap_get_their_own_undo_step() {
        let mut session = EditSession::new("");
        let t0 = Instant::now();
        type_char(&mut session, 'a', t0);
        type_char(
            &mut session,
            'b',
            t0 + CHECKPOINT_GAP + Duration::from_millis(1),
        );
        session.undo();
        assert_eq!(session.text(), "a");
        session.undo();
        assert_eq!(session.text(), "");
    }

    #[test]
    fn mark_saved_clears_dirty_only_when_the_text_still_matches() {
        let mut session = EditSession::new("hello");
        type_char(&mut session, '!', Instant::now());
        // A save captured "hello!" and completed, but more typing happened meanwhile.
        type_char(&mut session, '?', Instant::now() + CHECKPOINT_GAP * 2);
        session.mark_saved(false);
        assert!(session.is_dirty(), "newer edits must not be marked clean");
    }

    fn select_all(session: &mut EditSession) {
        session.content.perform(Action::SelectAll);
    }

    #[test]
    fn bold_wraps_the_selection() {
        let mut session = EditSession::new("hello");
        select_all(&mut session);
        session.insert_markdown(MarkdownInsert::Bold, Instant::now());
        assert_eq!(session.text(), "**hello**");
    }

    #[test]
    fn bold_with_nothing_selected_leaves_the_caret_between_the_markers() {
        let mut session = EditSession::new("");
        session.insert_markdown(MarkdownInsert::Bold, Instant::now());
        assert_eq!(session.text(), "****");
        // Typing right where `insert_markdown` left the caret, without jumping anywhere first
        // (unlike `type_char`, which always jumps to the document's end).
        session.perform(Action::Edit(Edit::Insert('x')), Instant::now());
        assert_eq!(
            session.text(),
            "**x**",
            "typing lands between the markers, not after them"
        );
    }

    #[test]
    fn heading_prefixes_the_line_regardless_of_caret_column() {
        let mut session = EditSession::new("hello");
        session.content.perform(Action::Move(Motion::DocumentEnd));
        session.insert_markdown(MarkdownInsert::Heading, Instant::now());
        assert_eq!(session.text(), "# hello");
    }

    #[test]
    fn bullet_list_and_quote_prefix_the_line_too() {
        let mut bullet = EditSession::new("item");
        bullet.insert_markdown(MarkdownInsert::BulletList, Instant::now());
        assert_eq!(bullet.text(), "- item");
        let mut quote = EditSession::new("said");
        quote.insert_markdown(MarkdownInsert::Quote, Instant::now());
        assert_eq!(quote.text(), "> said");
    }

    #[test]
    fn link_wraps_the_selection_as_text_with_a_selected_url_placeholder() {
        let mut session = EditSession::new("docs");
        select_all(&mut session);
        session.insert_markdown(MarkdownInsert::Link, Instant::now());
        assert_eq!(session.text(), "[docs](url)");
        assert_eq!(
            session.content.selection().as_deref(),
            Some("url"),
            "the placeholder is selected so typing a real address replaces it"
        );
    }

    #[test]
    fn link_with_nothing_selected_uses_a_placeholder_label() {
        let mut session = EditSession::new("");
        session.insert_markdown(MarkdownInsert::Link, Instant::now());
        assert_eq!(session.text(), "[link text](url)");
    }
}
