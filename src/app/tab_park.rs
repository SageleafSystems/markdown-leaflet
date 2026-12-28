// SPDX-License-Identifier: GPL-3.0-or-later
//! What a folder tab carries beyond its root (STORY-018.02): everything doc-009's table marks
//! per-tab, captured as one struct so `State::park_active_tab`/`restore_tab` must construct and
//! destructure it exhaustively — adding a field here without touching both fails to compile.
//! `domain::tabs::TabSet` tracks the roots and their order; this is what sits beside each one
//! while it isn't the active tab.
//!
//! Not every per-tab field lives here. Three kinds are deliberately left on `State`/`NavState`
//! instead, and `park_active_tab` destructures `NavState` with no `..` so a newly added
//! `NavState` field forces a choice between them:
//! - Generation counters (`open_generation`, `load_generation`, `content_search_generation`,
//!   `scan_in_flight`, `generation`, `opening`, `opening_view`) must stay window-wide: doc-009
//!   is explicit that two tabs must never share one, since that is what lets a late async reply
//!   for a parked tab be told apart from one for the active tab.
//! - The shared Recent list's browsing cursor (`recent_cursor`, `recent_hold`,
//!   `reveal_in_files`) is window-wide because the list itself (`State::recents`) is too.
//! - Ephemeral in-flight flags (`loading`, `reload_in_flight`, `write_in_flight`,
//!   `write_dirty`, `git_loading`, `git_refresh_pending`, `git_op_in_flight`, `diff_loading`,
//!   `save_status`, `error`) and caches (`images`, `diagrams`, `diagrams_shown_as_source`,
//!   `image_preview`, `thumbnails`, plus the derived `selection`/`selecting`/`autoscroll`/
//!   `leaves`/`focus_targets`/`focused`) are reset on park and rebuilt on restore rather than
//!   carried: existing staleness guards (`folder_scanned`'s root check, `GitStatusLoaded`'s and
//!   `DiffLoaded`'s path checks) already drop a reply that no longer matches `self.mode`, and
//!   `State::refresh_selection` already derives the rest from the document that was just
//!   restored.
//!
//! A handful of other per-tab fields live directly on `State`, not `NavState` (`find`, `git`,
//! `git_commit_message`, `git_commit_error`, `diff_lines`, `diff_path`, `document_view`,
//! `edit`, `editing`, `edit_border`, `gutters.left_tab`). `park_active_tab`/`restore_tab` move
//! them by name; this is not compiler-enforced the way `NavState`'s fields are, since they
//! don't share a struct to destructure. Moving them onto `NavState` to close that gap would
//! mean renaming `self.find`, `self.git`, and the rest across dozens of call sites for a corner
//! case — the "rewrites every call site for no visible gain" doc-009 warns against. This small,
//! already-enumerated set is the accepted tradeoff.

use super::state::{DocumentView, FindState, NavDrag, NavPress, PendingDiscard};
use crate::domain::create::NewItem;
use crate::domain::diff::DiffLine;
use crate::domain::document::Document;
use crate::domain::edit::EditSession;
use crate::domain::folder::{NavLayout, SearchScope};
use crate::domain::git::GitWorkspaceStatus;
use crate::domain::history::History;
use crate::gutter::LeftTab;
use crate::gutter::motion::Eased;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

/// A folder tab's state while it is not the active one. See the module doc for which fields
/// this does and does not cover, and why.
pub(crate) struct ParkedTab {
    pub(crate) root: PathBuf,
    pub(crate) files: Vec<PathBuf>,
    pub(crate) query: String,
    pub(crate) selected: Option<Document>,
    pub(crate) find: FindState,
    pub(crate) left_tab: LeftTab,
    pub(crate) cursor: Option<PathBuf>,
    pub(crate) last_scan: Duration,
    pub(crate) expanded: BTreeSet<PathBuf>,
    pub(crate) layout: NavLayout,
    pub(crate) history: History,
    pub(crate) history_target: Option<usize>,
    pub(crate) scroll_y: f32,
    pub(crate) draft: Option<NewItem>,
    pub(crate) draft_hover: bool,
    pub(crate) pending_delete: Option<PathBuf>,
    pub(crate) pending_external: Option<PathBuf>,
    pub(crate) pending_discard: Option<PendingDiscard>,
    pub(crate) edit_after_load: bool,
    pub(crate) external_always: bool,
    pub(crate) search_scope: SearchScope,
    pub(crate) content_query: String,
    pub(crate) content_matches: Vec<PathBuf>,
    pub(crate) press: Option<NavPress>,
    pub(crate) drag: Option<NavDrag>,
    pub(crate) undo_toast: Option<u64>,
    pub(crate) git: Option<GitWorkspaceStatus>,
    pub(crate) git_commit_message: String,
    pub(crate) git_commit_error: Option<String>,
    pub(crate) diff_lines: Option<Vec<DiffLine>>,
    pub(crate) diff_path: Option<PathBuf>,
    pub(crate) document_view: DocumentView,
    pub(crate) edit: Option<EditSession>,
    pub(crate) editing: bool,
    pub(crate) edit_border: Eased,
}

impl ParkedTab {
    /// A brand-new tab's starting snapshot (STORY-018.03): `root` just added to `TabSet`,
    /// nothing scanned or selected yet. `State::open_as_new_tab` restores this one tick, before
    /// the caller's own open (`request_open`/`show_workspace`, or an already-scanned result)
    /// fills it in for real, through the same "replace the active tab" path every open uses.
    pub(crate) fn blank(root: PathBuf) -> Self {
        Self {
            root,
            files: Vec::new(),
            query: String::new(),
            selected: None,
            find: FindState::default(),
            left_tab: LeftTab::Files,
            cursor: None,
            last_scan: Duration::ZERO,
            expanded: BTreeSet::new(),
            layout: NavLayout::default(),
            history: History::default(),
            history_target: None,
            scroll_y: 0.0,
            draft: None,
            draft_hover: false,
            pending_delete: None,
            pending_external: None,
            pending_discard: None,
            edit_after_load: false,
            external_always: false,
            search_scope: SearchScope::default(),
            content_query: String::new(),
            content_matches: Vec::new(),
            press: None,
            drag: None,
            undo_toast: None,
            git: None,
            git_commit_message: String::new(),
            git_commit_error: None,
            diff_lines: None,
            diff_path: None,
            document_view: DocumentView::default(),
            edit: None,
            editing: false,
            edit_border: Eased::default(),
        }
    }
}
