// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
use crate::app::tab_park::ParkedTab;
use crate::app::{LoadedWorkspace, Message};
use crate::config::{Config, ConfigError};
use crate::domain::create::NewItem;
use crate::domain::document::Document;
use crate::domain::edit::EditSession;
use crate::domain::folder::expand_file_ancestors;
use crate::domain::history::History;
use crate::domain::minimap::{Block, Geometry};
use crate::domain::recent;
use crate::domain::recent::{RecentItem, RecentKind};
use crate::domain::selection::{BlockId, Selection};
use crate::domain::session::{self, RestoredTab};
use crate::domain::tabs::{Focused, TabSet};
use crate::domain::walk::is_image_path;
use crate::domain::workspace::{OpenError, OpenRequest, SelectionIssue, Workspace};
use crate::gutter::motion::{Eased, Tween};
use crate::gutter::{GutterSide, GutterState, LeftTab};
use crate::layout::{self, LayoutPlan, Viewport, budget};
use crate::platform::opener::{Opener, SystemOpener};
use crate::ui::diagrams::DiagramStore;
use crate::ui::find_viewer;
use crate::ui::images::ImageStore;
use crate::ui::theme::{Appearance, AppearanceKind};
use iced::widget::markdown;
use iced::{Point, Task};
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

// `Mode` is one long-lived value in `State`, never stored in bulk, so the Folder
// variant's size costs nothing; boxing it would only add an indirection. Windows
// lays `Document` out just over clippy's 200-byte threshold.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Mode {
    Welcome,
    Folder {
        root: PathBuf,
        files: Vec<PathBuf>,
        query: String,
        selected: Option<Document>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialog {
    About,
    Shortcuts,
    /// Names the draft in `NavState::draft`; used when the tree has no room for an inline field.
    NewItem,
    /// Asks before moving `NavState::pending_delete` to the Trash.
    ConfirmDelete,
    /// Asks what to do with the linked file in `NavState::pending_external`.
    ExternalLink,
    /// Asks whether to Save, Discard, or Cancel before leaving a dirty editing session, for the
    /// action in `NavState::pending_discard` (issue #84).
    DiscardEditChanges,
    /// Views and edits `Config::exclude`, the folder scan's excluded file/folder patterns
    /// (issue #125).
    ExcludePatterns,
    /// Lists every changed file and its status from the git footer's menu (issue #77). Read-only:
    /// renders directly from `State::git`, never a snapshot, and never re-runs `git`.
    GitChangedFiles,
    /// Collects a commit message for the git footer menu's "Commit..." action (TASK-014.07). Its
    /// draft text lives in `State::git_commit_message`, not in this variant, same as `NewItem`'s
    /// draft lives in `NavState::draft`.
    GitCommit,
}

/// Which network write operation (TASK-014.06's `fetch`/`pull_rebase`/`push`) is currently running, if
/// any — `State::git_op_in_flight`. `stage_all`/`unstage_all`/`commit` are local and synchronous,
/// so they never set this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GitOp {
    Fetch,
    PullRebase,
    Push,
}

#[cfg(not(target_os = "macos"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppMenu {
    File,
    View,
    Help,
}

pub(crate) struct State {
    pub(crate) mode: Mode,
    pub(crate) find: FindState,
    pub(crate) error: Option<ErrorNotice>,
    pub(crate) config: Config,
    pub(crate) opener: Box<dyn Opener>,
    /// The open workspace's Git status (issue #77), or `None` outside a repository or before the
    /// first refresh finishes. Always for `Mode::Folder`'s root, never for whichever document or
    /// Recent-tab file happens to be selected.
    pub(crate) git: Option<crate::domain::git::GitWorkspaceStatus>,
    /// A `RefreshGitStatus` query is in flight; `git` still shows the last known status (if any)
    /// until it resolves (issue #77 §5).
    pub(crate) git_loading: bool,
    /// Something changed again while a `RefreshGitStatus` query was already in flight (TASK-041):
    /// `maybe_refresh_git_status` set this instead of starting a second query, so a burst of
    /// save/reload/scan events collapses to the in-flight query plus at most one trailing one,
    /// started once `GitStatusLoaded` sees this set.
    pub(crate) git_refresh_pending: bool,
    /// `Dialog::GitCommit`'s draft message, reset to empty each time the dialog opens.
    pub(crate) git_commit_message: String,
    /// `Dialog::GitCommit`'s inline error from the last failed commit, if any — shown in the
    /// dialog itself, not the app-wide error banner, so it sits next to the message that caused
    /// it.
    pub(crate) git_commit_error: Option<String>,
    /// A fetch/pull/push is in flight; the git menu disables all three while this is set and
    /// labels the running one "...ing" (TASK-014.09).
    pub(crate) git_op_in_flight: Option<GitOp>,
    /// Set from the hidden `--__ml-mock-git-status` flag: `refresh_git_status` applies this
    /// canned status instead of querying real `git`, for visually exercising the footer/menu
    /// across every state without a real repository in each one (`domain::git_mock`).
    pub(crate) mock_git_status: Option<crate::domain::git_mock::GitStatusPreset>,
    /// The preview pane's Diff view content (STORY-078), for `diff_path`; `None` while loading
    /// or when `document_view` isn't `Diff`. Recomputed on entry and on the same triggers
    /// `maybe_refresh_git_status` already reacts to (open, window focus, save, reload, manual
    /// refresh), never per frame (S7).
    pub(crate) diff_lines: Option<Vec<crate::domain::diff::DiffLine>>,
    /// The document path `diff_lines` was computed for -- a `DiffLoaded` reply for a path that's
    /// no longer open (the user switched files while it was in flight) is dropped, same
    /// staleness rule as `GitStatusLoaded`'s workspace root.
    pub(crate) diff_path: Option<PathBuf>,
    /// A `RefreshDiffView` query is in flight.
    pub(crate) diff_loading: bool,
    pub(crate) appearance: Appearance,
    pub(crate) gutters: GutterState,
    pub(crate) reading_layout: Option<ReadingLayout>,
    pub(crate) fullscreen: bool,
    /// Whether the toolbar search field has keyboard focus, as last reported by `FocusWatch`.
    pub(crate) search_focused: bool,
    /// The folder search had focus when the open dialog appeared; closing returns it there.
    pub(crate) dialog_restores_search: bool,
    /// How far the search field has expanded over the title: 0 at rest, 1 when focused.
    pub(crate) search_expand: Eased,
    pub(crate) viewport: Viewport,
    pub(crate) nav: NavState,
    pub(crate) minimap: MinimapState,
    pub(crate) recents: Vec<RecentItem>,
    pub(crate) menus: MenuState,
    /// The current drag-selected range over the rendered preview, if any;
    /// persists after mouse-up so it stays visible and copyable.
    pub(crate) selection: Option<Selection>,
    /// Whether the mouse button is currently down over a selectable leaf,
    /// i.e. whether pointer moves should extend `selection`.
    pub(crate) selecting: bool,
    /// Pixels per frame the preview scrolls during a drag near its edge.
    pub(crate) autoscroll: f32,
    /// The plain text of every selectable leaf in the current document, by
    /// `BlockId`, refreshed whenever the document (re)loads; read back by
    /// `Message::CopySelection`.
    pub(crate) leaves: Vec<(BlockId, String)>,
    /// Current document's headings, images, links, in doc order — Tab-focus targets
    /// (#116, #118). Refreshed alongside `leaves`; empty outside Preview.
    pub(crate) focus_targets: Vec<crate::domain::focus::Target>,
    /// Which `focus_targets` entry is Tab-focused, if any. Reset whenever
    /// `focus_targets` is recomputed.
    pub(crate) focused: Option<usize>,
    /// The local images of the open document and their load states.
    pub(crate) images: ImageStore,
    /// The `mermaid` fences of the open document and their render/rasterize states (STORY-056).
    pub(crate) diagrams: DiagramStore,
    /// Fences (by source text) a right-click toggled to show their source instead of the
    /// drawn diagram. Ephemeral: lasts while the document stays open, cleared when a
    /// different document opens, never saved.
    pub(crate) diagrams_shown_as_source: BTreeSet<String>,
    /// The image a nav row selected, shown in a dedicated read-only pane instead of being
    /// opened as a document (STORY-054). `None` when the nav selection is a document, or
    /// nothing at all.
    pub(crate) image_preview: Option<crate::ui::images::ImagePreview>,
    /// Nav-row thumbnails for the current folder's image files, decoded off the UI thread and
    /// bounded to a few concurrent decodes (STORY-054).
    pub(crate) thumbnails: crate::ui::thumbnails::ThumbnailStore,
    /// Footer's checkbox-save status: task-list write in flight, just finished, or failed
    /// (#68). Cleared on document change (no stale message from a previous file); otherwise
    /// only replaced by the next save event, so an error stays visible until superseded.
    pub(crate) save_status: Option<SaveStatus>,
    /// Rendered preview vs. raw Markdown source (#71). Resets to `Preview` on opening a
    /// different document, not on reload — so Source view stays put while watching an edit.
    pub(crate) document_view: DocumentView,
    /// Transient toasts stacked bottom-right (#43): confirmations and other non-blocking,
    /// non-error news, vs. `error`'s full-width banner for something needing a retry.
    /// Oldest first; newest lands at the bottom, closest to its corner.
    pub(crate) notifications: Vec<Notification>,
    /// The next id `State::notify` hands out, so `Message::DismissNotification`
    /// can name a specific toast even as others come and go around it.
    pub(crate) notification_seq: u64,
    /// Whether this binary is linked on the PATH; drives the menu item's label.
    pub(crate) cli_installed: bool,
    /// Multiplies the preview and source text size (issue #76). 1.0 is the
    /// default; `zoom_in`/`zoom_out`/`reset_zoom` keep it within `ZOOM_MIN`/`ZOOM_MAX`.
    pub(crate) zoom: f32,
    /// Metric card's value flashes toward accent color then eases back, right after copy;
    /// keyed by label. `AnimationTick` prunes finished tweens — stays empty when nothing
    /// just flashed.
    pub(crate) copy_flash: HashMap<&'static str, Tween>,
    /// Open document's in-memory editing session (#84), once Edit mode is entered. Kept alive
    /// across Preview↔Edit toggles (buffer, undo history, dirty state survive); cleared on
    /// document change or user discard.
    pub(crate) edit: Option<EditSession>,
    /// Viewport shows source editor, not preview/source view. Separate from `edit.is_some()`:
    /// Esc leaves the session alive but switches viewport back to Preview.
    pub(crate) editing: bool,
    /// How lit the accent border around the viewport is while editing: 0 at rest, 1 while
    /// `editing`.
    pub(crate) edit_border: Eased,
    /// The keyboard modifiers currently held, tracked live (STORY-074) so a nav drag's indicated
    /// move/copy action can flip the instant the drag-copy modifier is pressed or released,
    /// without waiting for a fresh key event.
    pub(crate) modifiers: iced::keyboard::Modifiers,
    /// Open folder tabs: their roots, order, and which is active (STORY-018.01).
    pub(crate) tabs: TabSet,
    /// Every non-active tab's parked state, indexed the same as `tabs.roots()`; the active
    /// index's slot is always `None` (its state lives directly in the fields above instead) —
    /// see `park_active_tab`/`restore_tab` (STORY-018.02).
    pub(crate) parked: Vec<Option<ParkedTab>>,
    /// A saved session's tabs not yet opened, and which one should end up active, while `boot`
    /// chains them in one at a time through `finish_open`/`continue_session_restore`
    /// (STORY-018.06) -- `None` once nothing from a restore remains, including when nothing was
    /// ever being restored. One `Option`, not two independently-nullable fields (S10): a queue
    /// with no target-active index, or the reverse, is not a state this app can be in.
    pub(crate) session_restore: Option<SessionRestore>,
    /// The launch path's own open request, captured in `boot` but held here until a session
    /// restore (if any) finishes populating `tabs` (STORY-018.06 AC#4) -- opened or focused by
    /// the normal `open_workspace_guarded` rules only once the restore's chain empties, since
    /// that is what lets it see every restored tab already in `self.tabs`.
    pub(crate) pending_launch: Option<OpenRequest>,
}

/// What `continue_session_restore` still needs to finish a session restore (STORY-018.06): the
/// saved tabs not yet opened, in order, and the index the saved session had active, which lines
/// up with `self.tabs`'s own index once every queued tab has been added in order.
pub(crate) struct SessionRestore {
    pub(crate) queue: VecDeque<RestoredTab>,
    pub(crate) target_active: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadingLayout {
    pub left: bool,
    pub right: bool,
    pub minimap: bool,
    pub left_tab: LeftTab,
}

/// `State::zoom`'s bounds and step, shared by the keyboard, menu, and tests.
pub(crate) const ZOOM_MIN: f32 = 0.5;
pub(crate) const ZOOM_MAX: f32 = 2.0;
pub(crate) const ZOOM_STEP: f32 = 0.1;

/// How long a self-dismissing confirmation toast (e.g. "Copied to clipboard.") stays up.
pub(crate) const QUICK_TOAST_DURATION: std::time::Duration = std::time::Duration::from_millis(1600);

/// What a toast is telling the user, which picks its icon and accent color (issue #126). No
/// `Error` kind: a failure the user needs to act on gets the persistent error banner
/// (`State::error`) instead of a toast that can disappear or get buried under others — add one
/// here, with a matching icon in `ui::icons`, only once a real toast needs to report a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotificationKind {
    Info,
    Success,
    Warning,
}

impl NotificationKind {
    fn icon(self) -> &'static str {
        match self {
            Self::Info => crate::ui::icons::INFO,
            Self::Success => crate::ui::icons::SUCCESS,
            Self::Warning => crate::ui::icons::WARNING,
        }
    }

    fn color(self, colors: &crate::ui::theme::Colors) -> iced::Color {
        match self {
            Self::Info | Self::Success => colors.accent,
            Self::Warning => colors.warning,
        }
    }
}

/// Which of a toast's two text blocks a [`Message::ToastTextAction`] names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToastTextField {
    Title,
    Detail,
}

/// A single toast: a title, and any action buttons alongside the always-present dismiss button.
/// The title and detail live only as `text_editor::Content` (never a plain `String`) so the view
/// can show them through a read-only `text_editor` and let the user select and copy them (issue
/// #126) — plain `text` has no selection of its own — with one value to keep in sync, not two.
#[derive(Debug, Clone)]
pub(crate) struct Notification {
    pub(crate) id: u64,
    pub(crate) kind: NotificationKind,
    pub(crate) title_text: iced::widget::text_editor::Content,
    /// Secondary lines under the title, drawn smaller and muted.
    pub(crate) detail_text: Option<iced::widget::text_editor::Content>,
    pub(crate) actions: Vec<(&'static str, Message)>,
}

impl Notification {
    /// Sets the detail text.
    pub(crate) fn set_detail(&mut self, detail: impl Into<String>) {
        self.detail_text = Some(iced::widget::text_editor::Content::with_text(
            &detail.into(),
        ));
    }

    pub(crate) fn icon(&self) -> &'static str {
        self.kind.icon()
    }

    pub(crate) fn color(&self, colors: &crate::ui::theme::Colors) -> iced::Color {
        self.kind.color(colors)
    }
}

/// Which way the open document is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DocumentView {
    #[default]
    Preview,
    Source,
    /// Read-only unified diff of the file against `HEAD` (STORY-078); see `diff_lines`.
    Diff,
}

/// The footer's checkbox-save status (issue #68), generalized so future document-write features
/// (issue #69's plugin interactions) can reuse the same slot instead of inventing another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SaveStatus {
    Saving,
    Saved(String),
    Failed(String),
    ReadOnly,
    ExternalChange,
}

impl SaveStatus {
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Saving => "Saving…".to_string(),
            Self::Saved(name) => format!("Saved {name}"),
            Self::Failed(reason) => format!("Save failed: {reason}"),
            Self::ReadOnly => "File is read-only".to_string(),
            Self::ExternalChange => "File changed externally".to_string(),
        }
    }
}

/// What the minimap draws: the preview's scroll geometry and its blocks.
#[derive(Default)]
pub(crate) struct MinimapState {
    pub(crate) geometry: Geometry,
    pub(crate) blocks: Vec<Block>,
    /// The content height the blocks were measured at; a change re-measures.
    pub(crate) measured_height: Option<f32>,
    /// Identifies the latest re-measure request, so earlier debounced ones are dropped.
    pub(crate) measure_generation: u64,
}

/// Folder-tree cursor, expansion, and rescan bookkeeping.
#[derive(Default)]
pub(crate) struct NavState {
    pub(crate) cursor: Option<PathBuf>,
    /// Recent keeps its own highlighted path when the Files tab is active.
    pub(crate) recent_cursor: Option<PathBuf>,
    /// The Recent order on screen, frozen by a pick from it; dropped once Recent is off screen.
    pub(crate) recent_hold: Option<Vec<PathBuf>>,
    /// A Recent pick changed the Files selection; scroll to it when Files is next on screen.
    pub(crate) reveal_in_files: bool,
    /// What the open in progress does to the sidebar once it lands.
    pub(crate) opening_view: ViewPolicy,
    /// Identifies the latest pending cursor move, so a superseded delayed open is discarded.
    pub(crate) generation: u64,
    pub(crate) scan_in_flight: bool,
    /// How long the last background folder rescan took; sets how often the next one runs.
    pub(crate) last_scan: std::time::Duration,
    /// Identifies the latest open of a folder or file, so a slower earlier one cannot replace it.
    pub(crate) open_generation: u64,
    /// The folder or file being opened in the background, shown in the footer until it is ready.
    pub(crate) opening: Option<OpenRequest>,
    /// Identifies the latest file open, so a slower earlier load cannot replace a newer one.
    pub(crate) load_generation: u64,
    /// A file load is in flight. The preview shows a loading indicator for it only when there is
    /// no document already on screen to keep showing — switching folder selection to a file,
    /// not file to file (issue #103's flash of "Select a file" while the new one loads).
    pub(crate) loading: bool,
    pub(crate) reload_in_flight: bool,
    /// Whether a checkbox-toggle write to the open document is in flight (issue #68); the
    /// live-reload poll skips a document while this is set, just like `reload_in_flight`.
    pub(crate) write_in_flight: bool,
    /// Set when a toggle arrives while `write_in_flight`; the in-flight write's completion
    /// handler notices this and immediately fires another write with the latest text, so rapid
    /// toggles are coalesced rather than lost or overwritten.
    pub(crate) write_dirty: bool,
    pub(crate) expanded: BTreeSet<PathBuf>,
    /// Tree or flat list (issue #123); per session.
    pub(crate) layout: crate::domain::folder::NavLayout,
    /// Documents visited this session, for Back and Forward.
    pub(crate) history: History,
    /// The history index a pending Back/Forward load will land on.
    pub(crate) history_target: Option<usize>,
    /// The preview's last read vertical scroll offset, read just before a
    /// navigation so the document being left can be restored later.
    pub(crate) scroll_y: f32,
    /// A new file or folder being named; nothing exists on disk until it is committed.
    pub(crate) draft: Option<NewItem>,
    /// Whether the pointer is over the draft's field, so a press elsewhere can be told apart.
    pub(crate) draft_hover: bool,
    /// The file the delete dialog is asking about.
    pub(crate) pending_delete: Option<PathBuf>,
    /// The linked Markdown file, outside the open folder, that the external-link dialog is about.
    pub(crate) pending_external: Option<PathBuf>,
    /// The action a `guard_dirty_action` call deferred, while the discard-changes dialog asks
    /// about the dirty editing session in the way (issue #84).
    pub(crate) pending_discard: Option<PendingDiscard>,
    /// Set by a double-click that asked to edit a file not already open (issue #84): once its
    /// `DocumentLoaded` lands, `files::document_loaded` starts editing it. Left `false` by a
    /// double-click deferred behind the discard-changes dialog, so cancelling or discarding
    /// there never leaves a later, unrelated load starting edit mode by surprise.
    pub(crate) edit_after_load: bool,
    /// The external-link dialog's "Always do this" checkbox.
    pub(crate) external_always: bool,
    /// Whether the toolbar search matches file names/paths or file contents (task #33).
    pub(crate) search_scope: crate::domain::folder::SearchScope,
    /// The query a completed content search's `content_matches` answers, so a result that
    /// arrives after the query changed again is told apart from one still current.
    pub(crate) content_query: String,
    /// Files whose text matched `content_query`, from the last completed background scan.
    pub(crate) content_matches: Vec<PathBuf>,
    /// Identifies the latest content-search request, so a slower earlier scan started before a
    /// later keystroke cannot overwrite `content_matches` with stale results.
    pub(crate) content_search_generation: u64,
    /// A nav row's press, watched for the drag threshold; cleared once it is released, or
    /// promoted into `drag` (STORY-074).
    pub(crate) press: Option<NavPress>,
    /// The in-progress drag-and-drop move/copy, once `press` crosses the threshold (STORY-074).
    pub(crate) drag: Option<NavDrag>,
    /// The notification id of the undo toast for the single most recent move or copy, if it is
    /// still showing; a new move/copy, or dismissing that toast, retires it (STORY-074).
    pub(crate) undo_toast: Option<u64>,
}

/// A nav row's press, not yet known to be a click or the start of a drag (STORY-074).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NavPress {
    /// The file or folder row pressed.
    pub(crate) source: PathBuf,
    /// Where the press began, so a later pointer position can be measured against it.
    pub(crate) origin: Point,
}

/// A nav drag-and-drop in progress (STORY-074): the row being moved or copied, and the valid
/// destination currently under the pointer, if any.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NavDrag {
    pub(crate) source: PathBuf,
    /// The folder (or the workspace root) currently hovered, already filtered to a legal
    /// destination; `None` while the pointer is over no valid target at all.
    pub(crate) hover: Option<PathBuf>,
    /// When `hover` last changed to its current value; `None` alongside `hover: None` (STORY-075).
    /// Drives hover-to-expand: a poll tick (`Message::NavHoverExpandTick`) checks this against
    /// `update::nav_drag::HOVER_EXPAND_DELAY` and expands the hovered folder once it elapses.
    pub(crate) hover_since: Option<std::time::Instant>,
}

/// What opening a workspace does to the sidebar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ViewPolicy {
    /// Reveal the left gutter on the Files tab.
    #[default]
    ShowFiles,
    /// Leave the sidebar as it is, for picks from Recent (STORY-070).
    Keep,
}

/// An action `State::guard_dirty_action` deferred behind `Dialog::DiscardEditChanges`, to
/// replay once the dialog resolves (issue #84).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PendingDiscard {
    OpenFile(PathBuf),
    OpenWorkspace(OpenRequest, ViewPolicy),
    ToggleFolder(PathBuf),
    SelectFolder(PathBuf),
    ExitEdit,
    HistoryBack,
    HistoryForward,
    CloseCurrent,
    Quit,
}

impl NavState {
    /// Makes any pending delayed open stale.
    pub(crate) fn invalidate_pending(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

/// Open menus and dialogs.
#[derive(Default)]
pub(crate) struct MenuState {
    pub(crate) dialog: Option<Dialog>,
    /// Which of the open dialog's `Control`s the keyboard is on.
    pub(crate) dialog_highlight: usize,
    #[cfg(not(target_os = "macos"))]
    pub(crate) active: Option<AppMenu>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) recent_open: bool,
    pub(crate) context: Option<ContextMenu>,
    /// The link under a right-click, reported by the preview leaf just before
    /// the surrounding area opens the menu; consumed by that open.
    pub(crate) context_link: Option<markdown::Uri>,
    /// The drawn image under a right-click, reported the same way as `context_link`.
    pub(crate) context_image: Option<crate::ui::images::ImageTarget>,
    /// The diagram or diagram-source view under a right-click, reported the same way as
    /// `context_image`.
    pub(crate) context_diagram: Option<crate::ui::diagrams::DiagramMenu>,
    /// The details panel's "Copy All" format, shown as its type indicator; changed by picking
    /// another format from its right-click dropdown.
    pub(crate) stats_format: crate::domain::stats::StatsFormat,
    /// The exclude-patterns dialog's "add a pattern" field (issue #125).
    pub(crate) exclude_input: String,
}

/// An open right-click menu: where it was opened and what it offers.
pub(crate) struct ContextMenu {
    pub(crate) position: Point,
    /// For a dropdown, the right edge of the control it hangs from: when the menu would cross
    /// the window's right edge it right-aligns to this instead of flipping a whole menu-width
    /// left of the control.
    pub(crate) anchor_right: Option<f32>,
    pub(crate) entries: Vec<ContextEntry>,
}

#[derive(Debug, Clone)]
pub(crate) enum ContextEntry {
    /// A row; a `None` message renders it disabled.
    Item {
        label: std::borrow::Cow<'static, str>,
        /// An `ui::icons` fragment drawn in the leading column.
        icon: Option<&'static str>,
        shortcut: Option<&'static str>,
        /// Draws a check in the leading column when there is no icon.
        checked: bool,
        message: Option<Message>,
        /// Why the row is disabled; drawn as an (i) icon whose tooltip says it.
        info: Option<std::borrow::Cow<'static, str>>,
        /// Color-only danger treatment (TASK-047, design draft): never the raised-chip
        /// hover/press state other rows get.
        destructive: bool,
    },
    Divider,
}

#[derive(Default)]
pub(crate) struct FindState {
    pub(crate) visible: bool,
    pub(crate) query: String,
    pub(crate) matches: Vec<usize>,
    pub(crate) active: usize,
}

pub(crate) struct ErrorNotice {
    pub(crate) message: String,
    pub(crate) retry: Option<Message>,
}

/// Says that part of the opened tree could not be read, naming the first folder.
fn unreadable_folders_notice(unreadable: &[PathBuf]) -> Option<ErrorNotice> {
    let first = unreadable.first()?;
    let name = first
        .file_name()
        .unwrap_or(first.as_os_str())
        .to_string_lossy();
    Some(ErrorNotice::new(
        match unreadable.len() {
            1 => format!("Couldn't read the folder “{name}”, so its files are not listed."),
            count => format!(
                "Couldn't read {count} folders, including “{name}”, so their files are not listed."
            ),
        },
        None,
    ))
}

impl ErrorNotice {
    pub(crate) fn new(message: impl std::fmt::Display, retry: Option<Message>) -> Self {
        Self {
            message: message.to_string(),
            retry,
        }
    }
}

/// Detects the OS light/dark preference once at launch. Falls back to the
/// dark palette (the app's original look) when the platform can't say —
/// headless Linux/CI environments included.
pub(crate) fn detect_appearance() -> AppearanceKind {
    match dark_light::detect() {
        Ok(dark_light::Mode::Light) => AppearanceKind::Light,
        _ => AppearanceKind::Dark,
    }
}

impl State {
    /// What the command line asked for; `main` only starts the window for a `Run`.
    fn launch() -> crate::domain::cli::Launch {
        match crate::domain::cli::parse(std::env::args().skip(1)) {
            crate::domain::cli::Invocation::Run(launch, _) => launch,
            _ => crate::domain::cli::Launch::default(),
        }
    }

    pub(crate) fn new() -> Self {
        let loaded = Config::load();
        let (mut config, config_error) = match loaded {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        // `--theme` applies to this run only; Reload Theme re-reads the saved one.
        if let Some(theme) = Self::launch().theme {
            config.theme.appearance = theme;
        }
        let system = detect_appearance();
        let (appearance, config_error) = match Appearance::from_config(&config, system) {
            Ok(appearance) => (appearance, config_error),
            Err(error) => (
                match system {
                    AppearanceKind::Dark => Appearance::DARK,
                    AppearanceKind::Light => Appearance::LIGHT,
                },
                Some(ConfigError::from(error)),
            ),
        };
        let state = Self {
            mode: Mode::Welcome,
            find: FindState::default(),
            error: config_error.map(|error| {
                ErrorNotice::new(error, Some(Message::MenuAction(MenuAction::ReloadTheme)))
            }),
            config,
            opener: Box::new(SystemOpener),
            git: None,
            git_loading: false,
            git_refresh_pending: false,
            git_commit_message: String::new(),
            git_commit_error: None,
            git_op_in_flight: None,
            mock_git_status: Self::launch().mock_git_status,
            diff_lines: None,
            diff_path: None,
            diff_loading: false,
            appearance,
            gutters: GutterState::default(),
            reading_layout: None,
            fullscreen: false,
            search_focused: false,
            dialog_restores_search: false,
            search_expand: Eased::default(),
            viewport: Viewport::default(),
            nav: NavState::default(),
            minimap: MinimapState::default(),
            recents: recent::load(),
            menus: MenuState::default(),
            selection: None,
            selecting: false,
            autoscroll: 0.0,
            leaves: Vec::new(),
            focus_targets: Vec::new(),
            focused: None,
            images: ImageStore::default(),
            diagrams: DiagramStore::default(),
            diagrams_shown_as_source: BTreeSet::new(),
            image_preview: None,
            thumbnails: crate::ui::thumbnails::ThumbnailStore::default(),
            save_status: None,
            document_view: DocumentView::default(),
            notifications: Vec::new(),
            notification_seq: 0,
            cli_installed: crate::command::cli_installed(),
            zoom: 1.0,
            copy_flash: HashMap::new(),
            edit: None,
            editing: false,
            edit_border: Eased::default(),
            modifiers: iced::keyboard::Modifiers::default(),
            tabs: TabSet::new(),
            parked: Vec::new(),
            session_restore: None,
            pending_launch: None,
        };

        // Finder hands over files to open as an Apple Event, which may arrive before the first
        // tick; register for it as early as possible.
        #[cfg(target_os = "macos")]
        crate::platform::macos_open::install();

        state
    }

    /// What a path on the command line asks to open, if it names a file or folder. Opened from
    /// `boot`, after the window exists, so a large folder does not delay it.
    pub(crate) fn startup_request() -> Option<OpenRequest> {
        let item = Self::recent_for_path(Self::launch().path?)?;
        Some(OpenRequest::from_recent(&item))
    }

    /// Starts restoring a saved session (STORY-018.06): opens `tabs`' first entry directly --
    /// `self.tabs` is still empty at boot, so `show_workspace`'s "replace the active tab"
    /// bookkeeping adds it instead of replacing anything -- and queues the rest to follow one
    /// at a time through `continue_session_restore`, chained off `finish_open` because
    /// `request_open` is single-flight (`nav.open_generation` only ever favors the latest call)
    /// and cannot have several folders loading for it at once. A no-op if `tabs` is empty,
    /// which `domain::session::load` never actually returns, but costs nothing to allow.
    pub(crate) fn begin_session_restore(
        &mut self,
        mut tabs: VecDeque<RestoredTab>,
        target_active: usize,
    ) -> Task<Message> {
        let Some(first) = tabs.pop_front() else {
            return Task::none();
        };
        self.session_restore = Some(SessionRestore {
            queue: tabs,
            target_active,
        });
        self.request_open(
            OpenRequest::folder(first.root, first.selected),
            ViewPolicy::ShowFiles,
        )
    }

    /// Opens the next tab of a session restore in progress, if any -- called unconditionally
    /// from `finish_open`, so most calls (no restore underway) are a no-op (STORY-018.06). Once
    /// the queue empties, switches to the tab the saved session had active (by now at the same
    /// index in `self.tabs`, since every queued tab was added in saved order) and drains
    /// `pending_launch` through the normal `open_workspace_guarded` rules (AC#4) -- which needs
    /// every restored tab already present, true only once this chain has finished.
    fn continue_session_restore(&mut self) -> Task<Message> {
        let Some(restore) = self.session_restore.as_mut() else {
            return Task::none();
        };
        let Some(next) = restore.queue.pop_front() else {
            // Only reachable once `restore` (borrowed above) was last used to call
            // `pop_front`, so NLL has already released it by the time this `take` runs.
            let Some(restore) = self.session_restore.take() else {
                return Task::none();
            };
            let switch = self.switch_tab(restore.target_active);
            let launch = self
                .pending_launch
                .take()
                .map_or_else(Task::none, |request| {
                    self.open_workspace_guarded(request, ViewPolicy::ShowFiles)
                });
            return Task::batch([switch, launch]);
        };
        Task::batch([
            self.open_as_new_tab(next.root.clone()),
            self.request_open(
                OpenRequest::folder(next.root, next.selected),
                ViewPolicy::ShowFiles,
            ),
        ])
    }

    /// A sample error, shown at startup when `MARKDOWN_LEAFLET_DEMO_ERROR` is set, so the error
    /// banner (issue #102) can be seen and tested without first causing a real failure. Debug
    /// builds only — this never ships.
    #[cfg(debug_assertions)]
    pub(crate) fn demo_error() -> Option<ErrorNotice> {
        std::env::var_os("MARKDOWN_LEAFLET_DEMO_ERROR").map(|_| {
            ErrorNotice::new(
                "Demo error: this is what the banner looks like (MARKDOWN_LEAFLET_DEMO_ERROR).",
                Some(Message::DismissError),
            )
        })
    }

    /// Opens several already-scanned folder tabs when `MARKDOWN_LEAFLET_SEED_TABS` names a count
    /// from 1 to 6, so the folder tab strip can be screenshotted (STORY-018.04 AC#8) without
    /// clicking through a folder picker that many times -- `boot` skips the normal startup open
    /// when this seeds anything. Names and the one seeded-dirty tab mirror
    /// `design/prototypes/folder-tabs/index.html`'s own `POOL`, including a same-named pair
    /// (AC#4) and one long name (AC#5's truncation). Debug builds only; never ships.
    #[cfg(debug_assertions)]
    pub(crate) fn seed_tabs_from_env(&mut self) {
        const NAMES: [(&str, &str); 6] = [
            ("guides", "handbook"),
            ("canon", "docs"),
            ("runbooks", "docs"),
            ("2026", "journal"),
            ("content", "a-client-site-with-a-very-long-folder-name"),
            ("bread", "recipes"),
        ];
        let Some(count) = std::env::var("MARKDOWN_LEAFLET_SEED_TABS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
        else {
            return;
        };
        let base =
            std::env::temp_dir().join(format!("markdown-leaflet-seed-{}", std::process::id()));
        for &(parent, name) in NAMES.iter().take(count.clamp(1, NAMES.len())) {
            let root = base.join(parent).join(name);
            let file = root.join("README.md");
            let _ = std::fs::create_dir_all(&root);
            let _ = std::fs::write(&file, format!("# {name}\n"));
            let selected = Document::open(file.clone()).ok();
            let _ = self.open_as_new_tab(root.clone());
            self.mode = Mode::Folder {
                root,
                files: vec![file],
                query: String::new(),
                selected,
            };
        }
        // The second tab's document starts dirty, matching the prototype's own seeded-dirty
        // entry, so the strip's unsaved-changes dot has something to show.
        if let Some(Some(parked)) = self.parked.get_mut(1) {
            let mut edit = EditSession::new("seeded");
            edit.perform(
                iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Insert(
                    '!',
                )),
                std::time::Instant::now(),
            );
            parked.edit = Some(edit);
        }
    }

    /// Whether `MARKDOWN_LEAFLET_DEMO_LOADING` is set, so the preview's loading indicator
    /// (issue #103) can be seen on demand instead of only during the instant a real file takes
    /// to load. Checked directly by the view, regardless of what is open. Debug builds only.
    #[cfg(debug_assertions)]
    pub(crate) fn demo_loading() -> bool {
        std::env::var_os("MARKDOWN_LEAFLET_DEMO_LOADING").is_some()
    }

    /// Pushes a sample notification toast, shown at startup when `MARKDOWN_LEAFLET_DEMO_TOAST`
    /// is set, so the toast's appearance (issue #126) can be checked against each theme without
    /// triggering a real save, undo, or theme reload. Debug builds only — this never ships.
    #[cfg(debug_assertions)]
    pub(crate) fn demo_toast(&mut self) {
        if std::env::var_os("MARKDOWN_LEAFLET_DEMO_TOAST").is_some() {
            self.notify(
                NotificationKind::Info,
                "Theme reloaded.",
                vec![("Undo", Message::DismissError)],
            );
            self.notify_detail(
                NotificationKind::Warning,
                "Changes discarded.",
                "This is what a detail line under the title looks like.",
            );
            self.notify(
                NotificationKind::Success,
                "Image cache cleared.",
                Vec::new(),
            );
            // A worst-case toast — a long title, a long detail, and several buttons — to check
            // the layout doesn't break down at its edges (issue #126).
            self.notify(
                NotificationKind::Warning,
                "This is a deliberately long title to check that it wraps instead of \
                 overlapping the close button or pushing the toast wider than its fixed width",
                vec![
                    ("Keep Both", Message::DismissError),
                    ("Replace", Message::DismissError),
                    ("Cancel", Message::DismissError),
                ],
            );
            if let Some(last) = self.notifications.last_mut() {
                last.set_detail(
                    "And a long detail line too, under the title and above the row of \
                     buttons, to check that it also wraps within the fixed toast width \
                     instead of spilling past its edge or squeezing the buttons below it.",
                );
            }
        }
    }

    /// The recent-item to open for `path`, a file or a folder; `None` if it is neither.
    pub(crate) fn recent_for_path(path: PathBuf) -> Option<RecentItem> {
        let kind = if path.is_dir() {
            RecentKind::Folder
        } else if path.is_file() {
            RecentKind::File
        } else {
            return None;
        };
        Some(RecentItem {
            kind,
            path,
            selected: None,
            root: None,
        })
    }

    /// A `State` with no disk access, for tests.
    #[cfg(test)]
    pub(crate) fn blank() -> Self {
        Self {
            mode: Mode::Welcome,
            find: FindState::default(),
            error: None,
            config: Config::default(),
            opener: Box::new(crate::testutil::RecordingOpener::default()),
            git: None,
            git_loading: false,
            git_refresh_pending: false,
            git_commit_message: String::new(),
            git_commit_error: None,
            git_op_in_flight: None,
            mock_git_status: None,
            diff_lines: None,
            diff_path: None,
            diff_loading: false,
            appearance: Appearance::DARK,
            gutters: GutterState::default(),
            reading_layout: None,
            fullscreen: false,
            search_focused: false,
            dialog_restores_search: false,
            search_expand: Eased::default(),
            viewport: Viewport::default(),
            nav: NavState::default(),
            minimap: MinimapState::default(),
            recents: Vec::new(),
            menus: MenuState::default(),
            selection: None,
            selecting: false,
            autoscroll: 0.0,
            leaves: Vec::new(),
            focus_targets: Vec::new(),
            focused: None,
            images: ImageStore::default(),
            diagrams: DiagramStore::default(),
            diagrams_shown_as_source: BTreeSet::new(),
            image_preview: None,
            thumbnails: crate::ui::thumbnails::ThumbnailStore::default(),
            save_status: None,
            document_view: DocumentView::default(),
            notifications: Vec::new(),
            notification_seq: 0,
            cli_installed: false,
            zoom: 1.0,
            copy_flash: HashMap::new(),
            edit: None,
            editing: false,
            edit_border: Eased::default(),
            modifiers: iced::keyboard::Modifiers::default(),
            tabs: TabSet::new(),
            parked: Vec::new(),
            session_restore: None,
            pending_launch: None,
        }
    }

    /// Queues a toast with a headline and muted detail lines under it.
    pub(crate) fn notify_detail(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.notify(kind, title, Vec::new());
        if let Some(last) = self.notifications.last_mut() {
            last.set_detail(detail);
        }
    }

    /// Queues a toast. `actions` pairs each button's label with the message it sends, in order.
    pub(crate) fn notify(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        actions: Vec<(&'static str, Message)>,
    ) {
        self.notification_seq += 1;
        self.notifications.push(Notification {
            id: self.notification_seq,
            kind,
            title_text: iced::widget::text_editor::Content::with_text(&title.into()),
            detail_text: None,
            actions,
        });
    }

    /// Queues a toast with no action buttons that dismisses itself after
    /// [`QUICK_TOAST_DURATION`] or another duration, for a quick confirmation that doesn't need
    /// the user to close it.
    pub(crate) fn notify_expiring(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        duration: std::time::Duration,
    ) -> Task<Message> {
        self.notify(kind, title, Vec::new());
        let id = self.notification_seq;
        Task::perform(
            async move { tokio::time::sleep(duration).await },
            move |()| Message::DismissNotification(id),
        )
    }

    pub(crate) fn zoom_in(&mut self) {
        self.zoom = Self::round_zoom((self.zoom + ZOOM_STEP).min(ZOOM_MAX));
    }

    pub(crate) fn zoom_out(&mut self) {
        self.zoom = Self::round_zoom((self.zoom - ZOOM_STEP).max(ZOOM_MIN));
    }

    /// Keeps repeated `zoom_in`/`zoom_out` presses on a clean step instead of drifting
    /// from `f32` rounding (1.0 + 0.1 + 0.1 + … is not exactly 1.3).
    fn round_zoom(zoom: f32) -> f32 {
        (zoom * 10.0).round() / 10.0
    }

    pub(crate) fn reset_zoom(&mut self) {
        self.zoom = 1.0;
    }

    pub(crate) fn remember(&mut self, kind: RecentKind, path: PathBuf, selected: Option<PathBuf>) {
        self.remember_item(RecentItem {
            kind,
            path: recent::absolute(&path),
            selected: selected.map(|path| recent::absolute(&path)),
            root: None,
        });
    }

    /// Remembers `path` as a file opened within the workspace rooted at `root` — unlike `remember`
    /// with `RecentKind::File`, this keeps that workspace so reopening the entry later, from
    /// another workspace, restores it instead of just the file's immediate parent (STORY-069
    /// D1/F3/F4).
    pub(crate) fn remember_file_in(&mut self, path: PathBuf, root: PathBuf) {
        self.remember_item(RecentItem::file(
            recent::absolute(&path),
            recent::absolute(&root),
        ));
    }

    /// Recent entries in the order the panel shows them.
    pub(crate) fn shown_recents(&self) -> Cow<'_, [RecentItem]> {
        match &self.nav.recent_hold {
            Some(held) => Cow::Owned(recent::in_held_order(&self.recents, held)),
            None => Cow::Borrowed(&self.recents),
        }
    }

    fn remember_item(&mut self, item: RecentItem) {
        recent::remember(&mut self.recents, item);
        if !self
            .recents
            .iter()
            .any(|item| Some(&item.path) == self.nav.recent_cursor.as_ref())
        {
            self.nav.recent_cursor = self.recents.first().map(|item| item.path.clone());
        }
        recent::save(&self.recents);
        #[cfg(target_os = "macos")]
        crate::platform::native_menu::refresh(&self.recents);
    }

    /// Starts opening a folder or file on a worker, so a big tree does not freeze the window. The
    /// result arrives as `Message::WorkspaceOpened`; until then the current view stays and the
    /// footer says what is opening.
    pub(crate) fn request_open(&mut self, request: OpenRequest, view: ViewPolicy) -> Task<Message> {
        self.nav.opening_view = view;
        self.nav.open_generation = self.nav.open_generation.wrapping_add(1);
        let generation = self.nav.open_generation;
        self.nav.opening = Some(request.clone());
        let rules = self.config.scan_rules();
        Task::perform(
            LoadedWorkspace::load(request.clone(), rules),
            move |loaded| Message::WorkspaceOpened(generation, request, loaded),
        )
    }

    /// Shows the opened workspace, or reports why it could not be opened, with a way to retry.
    pub(crate) fn finish_open(
        &mut self,
        request: OpenRequest,
        result: Result<Workspace, OpenError>,
    ) -> Task<Message> {
        self.nav.opening = None;
        let task = match result {
            Ok(workspace) => {
                let opened = match &request {
                    OpenRequest::File(_) => workspace.selected.as_ref().map(|doc| doc.path.clone()),
                    OpenRequest::Folder { .. } => None,
                    // Only a dropped *file* (not a folder or a zip, which opened as a folder)
                    // should also be remembered as one, same as `OpenRequest::File`.
                    OpenRequest::Dropped(path) => workspace
                        .selected
                        .as_ref()
                        .filter(|doc| doc.path == *path)
                        .map(|doc| doc.path.clone()),
                };
                let root = workspace.root.clone();
                let task = self.show_workspace(workspace, self.nav.opening_view);
                if let Some(opened) = opened {
                    self.remember_file_in(opened, root);
                }
                task
            }
            Err(err) => {
                tracing::warn!(context = "fs", error = %err, "failed to open");
                let retry = match request {
                    OpenRequest::File(path) => Message::FileOpened(Some(path)),
                    OpenRequest::Folder { root, selected } => {
                        Message::OpenRecent(RecentItem::folder(root, selected))
                    }
                    OpenRequest::Dropped(path) => Message::FileDropped(path),
                };
                self.error = Some(ErrorNotice::new(err.to_string(), Some(retry)));
                Task::none()
            }
        };
        // Unconditional, Ok or Err (STORY-018.06): a restored folder that failed to open (its
        // tab vanished between `session::load` and now) should not stall the rest of the
        // restore chain. A no-op whenever no restore is in progress.
        Task::batch([task, self.continue_session_restore()])
    }

    /// Finishes the open in progress right away, for tests, which cannot run a `Task`.
    #[cfg(test)]
    pub(crate) fn complete_pending_open(&mut self) {
        let request = self.nav.opening.clone().expect("an open should be pending");
        let result = request.run(&self.config.scan_rules());
        let generation = self.nav.open_generation;
        let _ = self.update(Message::WorkspaceOpened(
            generation,
            request,
            LoadedWorkspace::ready(result),
        ));
    }

    /// Shows a newly opened or changed workspace, and starts a fresh git-status query for its
    /// root — the open/change trigger of the footer's three refresh triggers (TASK-014.05; the
    /// other two are the manual Refresh Status action and window focus regain).
    pub(crate) fn show_workspace(
        &mut self,
        workspace: Workspace,
        view: ViewPolicy,
    ) -> Task<Message> {
        let Workspace {
            root,
            files,
            selected,
            issue,
            unreadable,
        } = workspace;
        // STORY-018.03 AC#1: every opening path that reaches here (the caller already checked
        // `existing_tab_for`, so `root` is never open in another tab) replaces the active tab's
        // root, or adds the first one at boot -- always `Focused::Added`.
        self.tabs.replace_active(root.clone());
        self.find = FindState::default();
        let restore_error = issue.map(|issue| {
            let retry = match &issue {
                SelectionIssue::Unreadable(error) => {
                    Some(Message::FileSelected(error.path.clone()))
                }
                SelectionIssue::Unavailable(_) => None,
            };
            ErrorNotice::new(issue.to_string(), retry)
        });
        let restore_error = restore_error.or_else(|| unreadable_folders_notice(&unreadable));
        let selected_path = selected.as_ref().map(|doc| doc.path.clone());
        self.nav.expanded.clear();
        self.nav.draft = None;
        if let Some(doc) = &selected_path {
            expand_file_ancestors(&root, doc, &mut self.nav.expanded);
        }
        self.remember(RecentKind::Folder, root.clone(), selected_path.clone());
        let image_files: Vec<PathBuf> = files
            .iter()
            .filter(|path| is_image_path(path))
            .cloned()
            .collect();
        self.mode = Mode::Folder {
            root,
            files,
            query: String::new(),
            selected,
        };
        // A workspace change ends the previous document's editing session.
        self.edit = None;
        self.editing = false;
        self.edit_border.snap_to(0.0);
        // ...and any nav image preview (STORY-054): it would otherwise keep showing a file
        // from the folder just left.
        self.image_preview = None;
        match view {
            // Worth seeing in the Files tree, even when Recent (or nothing) was showing.
            ViewPolicy::ShowFiles => {
                self.gutters.reveal(GutterSide::Left);
                self.gutters.left_tab = LeftTab::Files;
            }
            ViewPolicy::Keep => self.nav.reveal_in_files = true,
        }
        self.nav.history.clear();
        self.nav.history_target = None;
        self.nav.scroll_y = 0.0;
        if let Some(path) = &selected_path {
            self.nav.history.visit(path.clone());
        }
        self.nav.cursor = selected_path;
        self.nav.invalidate_pending();
        self.nav.scan_in_flight = false;
        self.nav.last_scan = std::time::Duration::ZERO;
        self.error = restore_error;
        self.refresh_selection();
        // Drop the previous workspace's status before querying the new root, so the footer
        // shows "Checking…" during the switch rather than the old repo's branch/counts under
        // the new workspace's name. Any fetch/pull/push from the old workspace is now stale too
        // (its reply will be discarded by the repo-root check, but the menu must not stay
        // disabled forever waiting for it).
        self.git = None;
        self.git_op_in_flight = None;
        self.git_refresh_pending = false;
        Task::batch([
            self.refresh_git_status(),
            self.start_thumbnails(image_files),
            self.load_images(),
            self.load_diagrams(),
        ])
    }

    /// Where each panel sits at the current window width.
    pub(crate) fn layout_plan(&self) -> LayoutPlan {
        layout::plan(self.viewport, self.gutters.intent())
    }

    /// The width available to the editing surface's text (and View Source's), capped in
    /// fullscreen the same way the preview's own `render_markdown` caps it. Shared so the
    /// editor's view and its caret-follow auto-scroll (`app/update/edit.rs`, `app/update/
    /// find.rs`) measure the same document against the same width instead of two formulas
    /// that could quietly drift apart.
    pub(crate) fn source_text_measure(&self) -> f32 {
        let plan = self.layout_plan();
        if self.fullscreen {
            plan.text_measure().min(860.0 - budget::PREVIEW_PADDING)
        } else {
            plan.text_measure()
        }
    }

    pub(crate) fn title(&self) -> String {
        // A leading dot is the title bar/taskbar convention nearly every native text editor
        // uses for unsaved changes (STORY-082.04) — the one place a glance always lands,
        // unlike the footer status line it sits alongside here.
        let dirty = if self.has_unsaved_edit() { "• " } else { "" };
        match &self.mode {
            Mode::Welcome => "Markdown Leaflet".to_string(),
            Mode::Folder {
                selected: Some(doc),
                ..
            } => format!("{dirty}{} — Markdown Leaflet", doc.display_title()),
            Mode::Folder { root, .. } => format!(
                "{dirty}{} — Markdown Leaflet",
                root.file_name().unwrap_or_default().to_string_lossy()
            ),
        }
    }

    /// The document currently on screen, regardless of mode — used by the
    /// toolbar actions (Open With, Share, Inspector) that don't care how
    /// the user got here.
    /// The open folder's root, when a folder (or a file's parent) is open.
    pub(crate) fn root(&self) -> Option<&std::path::Path> {
        match &self.mode {
            Mode::Welcome => None,
            Mode::Folder { root, .. } => Some(root),
        }
    }

    /// `path` relative to the open folder (see `folder::relative_to`); whole when no folder is open.
    pub(crate) fn relative_path(&self, path: &std::path::Path) -> String {
        match self.root() {
            Some(root) => crate::domain::folder::relative_to(root, path),
            None => path.display().to_string(),
        }
    }

    pub(crate) fn current_document(&self) -> Option<&Document> {
        match &self.mode {
            Mode::Welcome => None,
            Mode::Folder { selected, .. } => selected.as_ref(),
        }
    }

    /// Files matching the search bar's `query`, under whichever scope is active (task #33): a
    /// title fuzzy-match (unchanged), or the last completed content scan for `query` — empty,
    /// rather than stale, while that scan is still in flight.
    pub(crate) fn visible_matches<'a>(
        &'a self,
        root: &'a std::path::Path,
        files: &'a [PathBuf],
        query: &str,
    ) -> Vec<&'a PathBuf> {
        match self.nav.search_scope {
            crate::domain::folder::SearchScope::Titles => {
                crate::domain::folder::matching_files(root, files, query)
            }
            crate::domain::folder::SearchScope::Content => {
                if query.trim().is_empty() {
                    files.iter().collect()
                } else if self.nav.content_query == query {
                    self.nav.content_matches.iter().collect()
                } else {
                    Vec::new()
                }
            }
            crate::domain::folder::SearchScope::Both => {
                if query.trim().is_empty() {
                    return files.iter().collect();
                }
                let mut combined = crate::domain::folder::matching_files(root, files, query);
                if self.nav.content_query == query {
                    for extra in &self.nav.content_matches {
                        if !combined.contains(&extra) {
                            combined.push(extra);
                        }
                    }
                }
                combined
            }
        }
    }

    /// The substring the open document's body should highlight on top of whatever the
    /// in-document Find bar already highlights (task #38): the folder search bar's own `query`,
    /// when it is matching file contents and `path` is one of the files it matched. Without
    /// this, `query` only ever decided which files were *listed* in the nav — never what was
    /// highlighted once one of them was opened. Empty whenever the Find bar already owns the
    /// highlight, the search bar isn't searching content, the query is blank, or `content_query`
    /// is stale (a scan for a later keystroke is still in flight).
    pub(crate) fn content_highlight<'a>(&'a self, path: &std::path::Path, query: &str) -> &'a str {
        if self.find.visible
            || query.trim().is_empty()
            || !self.nav.search_scope.needs_content_scan()
            || self.nav.content_query != query
            || !self.nav.content_matches.iter().any(|m| m == path)
        {
            return "";
        }
        &self.nav.content_query
    }

    /// The active input surfaces, innermost first, for `keymap::resolve`.
    /// Mirrors today's Escape precedence: a context/app menu closes before
    /// a dialog would, and either closes before the Find bar or a leftover
    /// selection. `View` and `Global` are always present.
    /// Whether a context menu, or (off macOS) the in-window/native-style menu bar, is open —
    /// shared by `input_scopes` and the Escape-exits-edit-mode special case in
    /// `update_keyboard`, so the two can't drift apart on what counts as "something already
    /// layered over the editor."
    pub(crate) fn menu_open(&self) -> bool {
        #[cfg(not(target_os = "macos"))]
        return self.menus.context.is_some()
            || self.menus.active.is_some()
            || self.menus.recent_open;
        #[cfg(target_os = "macos")]
        self.menus.context.is_some()
    }

    pub(crate) fn input_scopes(&self) -> Vec<crate::domain::keymap::Scope> {
        use crate::domain::keymap::Scope;
        let mut scopes = Vec::with_capacity(5);
        let menu_open = self.menu_open();
        if menu_open {
            scopes.push(Scope::Menu);
        }
        // A dialog is modal: nothing behind it hears the keyboard.
        if self.active_dialog().is_some() {
            scopes.push(Scope::Dialog);
            return scopes;
        }
        // An open menu owns navigation and editing keys. Global shortcuts still work.
        if menu_open {
            scopes.push(Scope::Global);
            return scopes;
        }
        // The focused search field is the keyboard's innermost surface after a menu or dialog,
        // so it also outranks an open Find bar.
        if self.search_focused {
            scopes.push(Scope::Search);
        }
        if self.find.visible {
            scopes.push(Scope::Find);
        }
        if self.editing {
            scopes.push(Scope::Edit);
        }
        scopes.push(Scope::View);
        scopes.push(Scope::Global);
        scopes
    }

    /// Clears any selection and recomputes `leaves` from the current
    /// document, called whenever it's replaced (opened or reloaded) since a
    /// stale selection or leaf text would no longer line up with it, or
    /// whenever `document_view` toggles, since Preview and Source don't
    /// share a leaf numbering.
    pub(crate) fn refresh_selection(&mut self) {
        self.sync_source_session();
        self.menus.context = None;
        self.selection = None;
        self.selecting = false;
        self.autoscroll = 0.0;
        self.leaves = self
            .current_document()
            .map(|doc| match self.document_view {
                DocumentView::Preview
                    if doc.kind == crate::domain::document::DocumentKind::Plugin =>
                {
                    doc.plugin
                        .as_ref()
                        .map(|parsed| crate::app::view::plugin_leaf_texts(&parsed.elements))
                        .unwrap_or_default()
                }
                DocumentView::Preview => find_viewer::leaf_texts(&doc.items, self.appearance),
                // The editor owns its own selection; Diff has no `markdown::Item`s or leaves at
                // all, just static rows (STORY-078).
                DocumentView::Source | DocumentView::Diff => Vec::new(),
            })
            .unwrap_or_default();
        // Tab focus (issue #116) only makes sense over the rendered preview, whose items carry
        // the headings, images, and links; Source/Diff have no `markdown::Item`s to walk.
        self.focus_targets = match self.document_view {
            DocumentView::Preview => self
                .current_document()
                .map(|doc| crate::domain::focus::targets(&doc.items))
                .unwrap_or_default(),
            DocumentView::Source | DocumentView::Diff => Vec::new(),
        };
        self.focused = None;
    }

    /// Whether the document pane is the text editor: editing, or View Source, which is the same
    /// surface read-only.
    pub(crate) fn showing_editor(&self) -> bool {
        self.editing || self.document_view == DocumentView::Source
    }

    /// Whether the buffer holds changes that aren't on disk.
    pub(crate) fn has_unsaved_edit(&self) -> bool {
        self.edit.as_ref().is_some_and(EditSession::is_dirty)
    }

    /// Keeps the buffer in step with the document. A clean buffer that no longer matches it
    /// (a checkbox was ticked, say) is dropped, and View Source gets one to show. Unsaved
    /// changes are never touched.
    pub(crate) fn sync_source_session(&mut self) {
        if self.editing || self.has_unsaved_edit() {
            return;
        }
        let Some(raw) = self.current_document().map(|doc| doc.raw.as_str()) else {
            return;
        };
        if self.edit.as_ref().is_some_and(|edit| edit.text() == raw) {
            return;
        }
        self.edit = (self.document_view == DocumentView::Source).then(|| EditSession::new(raw));
    }

    /// Whether the open document is plain text (issue #79), which has no rendered form to
    /// switch away from.
    pub(crate) fn is_text_document(&self) -> bool {
        self.current_document()
            .is_some_and(|doc| doc.kind == crate::domain::document::DocumentKind::Text)
    }

    /// Switches between the rendered preview and the raw Markdown source (issue #71), redoing
    /// selection and find state, since neither carries over between the two leaf numberings.
    /// Does nothing while editing: the view underneath is where leaving the editor returns to.
    /// From Diff (STORY-078), this always lands on Source, same as pressing it from Preview --
    /// only pressing it while already on Source toggles back to Preview.
    pub(crate) fn toggle_document_view(&mut self) {
        if self.editing || self.is_text_document() {
            return;
        }
        self.document_view = match self.document_view {
            DocumentView::Preview | DocumentView::Diff => DocumentView::Source,
            DocumentView::Source => DocumentView::Preview,
        };
        self.refresh_selection();
        self.refresh_find();
    }

    /// The open document's git-gutter status (STORY-077's map), restricted to what the Diff
    /// toggle treats as "something to diff": present, in a repo, changed, and not a merge
    /// conflict (diffing a conflict is out of scope -- see the spec doc). `None` means the
    /// toolbar's Diff button renders grayed.
    pub(crate) fn diff_gutter_status(&self) -> Option<crate::domain::nav_git_status::GutterStatus> {
        let doc = self.current_document()?;
        let nav_git_status = self.nav_git_status()?;
        match nav_git_status.file(&doc.path) {
            Some(crate::domain::nav_git_status::GutterStatus::Conflicted) => None,
            status => status,
        }
    }

    /// Switches into or out of the preview pane's read-only Diff view (STORY-078), mirroring
    /// `toggle_document_view`'s on/off rule: `Preview`/`Source` -> `Diff` when
    /// `diff_gutter_status` has something to show, `Diff` -> `Preview`. Does nothing while
    /// editing, same as `toggle_document_view`. Returns whether Diff was just entered -- the
    /// caller (`update_git`) starts `refresh_diff_view` only then, never on every toggle.
    pub(crate) fn toggle_diff_view(&mut self) -> bool {
        if self.editing {
            return false;
        }
        let entering = match self.document_view {
            DocumentView::Diff => false,
            DocumentView::Preview | DocumentView::Source => self.diff_gutter_status().is_some(),
        };
        self.document_view = if self.document_view == DocumentView::Diff {
            DocumentView::Preview
        } else if entering {
            DocumentView::Diff
        } else {
            return false;
        };
        if !entering {
            self.diff_lines = None;
            self.diff_path = None;
        }
        self.refresh_selection();
        self.refresh_find();
        entering
    }

    /// Takes the active tab's per-tab state out of `State`/`NavState` and resets those fields
    /// to a blank slate, for `restore_tab` to fill right back in with another tab's (STORY-018.02).
    /// Window-wide fields (the generation counters, the Recent cursor, in-flight flags, caches)
    /// are left alone; `tab_park`'s module doc says why. Panics if no folder is open: callers
    /// only park an active tab, and `TabSet::active_root` being `Some` is what makes one active.
    pub(crate) fn park_active_tab(&mut self) -> ParkedTab {
        let Mode::Folder {
            root,
            files,
            query,
            selected,
        } = std::mem::replace(&mut self.mode, Mode::Welcome)
        else {
            unreachable!("park_active_tab called with no folder open")
        };
        let NavState {
            cursor,
            recent_cursor,
            recent_hold,
            reveal_in_files,
            opening_view,
            generation,
            scan_in_flight,
            last_scan,
            open_generation,
            opening,
            load_generation,
            loading: _,
            reload_in_flight: _,
            write_in_flight: _,
            write_dirty: _,
            expanded,
            layout,
            history,
            history_target,
            scroll_y,
            draft,
            draft_hover,
            pending_delete,
            pending_external,
            pending_discard,
            edit_after_load,
            external_always,
            search_scope,
            content_query,
            content_matches,
            content_search_generation,
            press,
            drag,
            undo_toast,
        } = std::mem::take(&mut self.nav);
        // Every per-tab field starts fresh, same as `show_workspace` resets them for a newly
        // opened workspace today; every window-wide one (named in `tab_park`'s module doc)
        // carries straight over.
        self.nav = NavState {
            cursor: None,
            recent_cursor,
            recent_hold,
            reveal_in_files,
            opening_view,
            generation,
            scan_in_flight,
            last_scan: std::time::Duration::ZERO,
            open_generation,
            opening,
            load_generation,
            loading: false,
            reload_in_flight: false,
            write_in_flight: false,
            write_dirty: false,
            expanded: BTreeSet::new(),
            layout: crate::domain::folder::NavLayout::default(),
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
            search_scope: crate::domain::folder::SearchScope::default(),
            content_query: String::new(),
            content_matches: Vec::new(),
            content_search_generation,
            press: None,
            drag: None,
            undo_toast: None,
        };

        self.error = None;
        self.selection = None;
        self.selecting = false;
        self.autoscroll = 0.0;
        self.leaves.clear();
        self.focus_targets.clear();
        self.focused = None;
        self.save_status = None;
        self.image_preview = None;
        self.images = ImageStore::default();
        self.diagrams = DiagramStore::default();
        self.diagrams_shown_as_source.clear();
        self.thumbnails = crate::ui::thumbnails::ThumbnailStore::default();
        self.git_loading = false;
        self.git_refresh_pending = false;
        self.git_op_in_flight = None;
        self.diff_loading = false;

        ParkedTab {
            root,
            files,
            query,
            selected,
            find: std::mem::take(&mut self.find),
            left_tab: self.gutters.left_tab,
            cursor,
            last_scan,
            expanded,
            layout,
            history,
            history_target,
            scroll_y,
            draft,
            draft_hover,
            pending_delete,
            pending_external,
            pending_discard,
            edit_after_load,
            external_always,
            search_scope,
            content_query,
            content_matches,
            press,
            drag,
            undo_toast,
            git: self.git.take(),
            git_commit_message: std::mem::take(&mut self.git_commit_message),
            git_commit_error: self.git_commit_error.take(),
            diff_lines: self.diff_lines.take(),
            diff_path: self.diff_path.take(),
            document_view: std::mem::take(&mut self.document_view),
            edit: self.edit.take(),
            editing: std::mem::take(&mut self.editing),
            edit_border: self.edit_border,
        }
    }

    /// Puts a parked tab's state back as the active tab's (STORY-018.02), mirroring
    /// `park_active_tab`. Does not itself start the rescan/git-refresh/reload-if-changed that
    /// activating a tab should (`update::files::activate_tab` does); callers chain that in.
    pub(crate) fn restore_tab(&mut self, parked: ParkedTab) {
        let ParkedTab {
            root,
            files,
            query,
            selected,
            find,
            left_tab,
            cursor,
            last_scan,
            expanded,
            layout,
            history,
            history_target,
            scroll_y,
            draft,
            draft_hover,
            pending_delete,
            pending_external,
            pending_discard,
            edit_after_load,
            external_always,
            search_scope,
            content_query,
            content_matches,
            press,
            drag,
            undo_toast,
            git,
            git_commit_message,
            git_commit_error,
            diff_lines,
            diff_path,
            document_view,
            edit,
            editing,
            edit_border,
        } = parked;
        self.mode = Mode::Folder {
            root,
            files,
            query,
            selected,
        };
        self.find = find;
        self.gutters.left_tab = left_tab;
        self.nav.cursor = cursor;
        self.nav.last_scan = last_scan;
        self.nav.expanded = expanded;
        self.nav.layout = layout;
        self.nav.history = history;
        self.nav.history_target = history_target;
        self.nav.scroll_y = scroll_y;
        self.nav.draft = draft;
        self.nav.draft_hover = draft_hover;
        self.nav.pending_delete = pending_delete;
        self.nav.pending_external = pending_external;
        self.nav.pending_discard = pending_discard;
        self.nav.edit_after_load = edit_after_load;
        self.nav.external_always = external_always;
        self.nav.search_scope = search_scope;
        self.nav.content_query = content_query;
        self.nav.content_matches = content_matches;
        self.nav.press = press;
        self.nav.drag = drag;
        self.nav.undo_toast = undo_toast;
        self.git = git;
        self.git_commit_message = git_commit_message;
        self.git_commit_error = git_commit_error;
        self.diff_lines = diff_lines;
        self.diff_path = diff_path;
        self.document_view = document_view;
        self.edit = edit;
        self.editing = editing;
        self.edit_border = edit_border;
        self.error = None;
        self.image_preview = None;
        // Derives `leaves`/`focus_targets`/`focused`/`selection` from the document and view
        // just restored, and syncs the Source-view buffer -- the same derivation any other
        // document/view change already goes through, so nothing here duplicates `find`'s or
        // `edit`'s restored value.
        self.refresh_selection();
    }

    /// Switches the active tab to `index`, parking the current one and restoring `index`'s --
    /// a no-op if `index` is already active or out of range (STORY-018.02). Every non-active
    /// tab index must already hold a parked snapshot (`self.parked[index]` is `Some`): `close`
    /// and `open_as_new_tab` are the two places that keep that true for a tab this never parked
    /// before. The `expect` on an always-populated parked slot is an internal invariant those
    /// callers keep, not a thing a user action can trigger.
    pub(crate) fn switch_tab(&mut self, index: usize) -> Task<Message> {
        let previous_active = self.tabs.active_index();
        if previous_active == Some(index) || index >= self.tabs.len() {
            return Task::none();
        }
        self.switch_to_parked(previous_active, index)
    }

    /// Moves to the next folder tab, wrapping around (Ctrl/⌘+Tab, doc-008's Keyboard section,
    /// STORY-018.05 AC#1) -- a no-op with fewer than two tabs open (AC#3), the same guard
    /// `folder_tab_strip` uses to decide whether to show the strip at all.
    pub(crate) fn switch_to_next_tab(&mut self) -> Task<Message> {
        if self.tabs.len() < 2 {
            return Task::none();
        }
        let previous_active = self.tabs.active_index();
        let Some(index) = self.tabs.next() else {
            return Task::none();
        };
        self.switch_to_parked(previous_active, index)
    }

    /// Moves to the previous folder tab, wrapping around (Ctrl/⌘+Shift+Tab); see
    /// `switch_to_next_tab`.
    pub(crate) fn switch_to_previous_tab(&mut self) -> Task<Message> {
        if self.tabs.len() < 2 {
            return Task::none();
        }
        let previous_active = self.tabs.active_index();
        let Some(index) = self.tabs.previous() else {
            return Task::none();
        };
        self.switch_to_parked(previous_active, index)
    }

    /// Takes `index`'s parked snapshot and hands off to `switch_to` -- the shared tail of
    /// `switch_tab` and the Ctrl+Tab/Ctrl+Shift+Tab cycling above (STORY-018.05). `previous_active`
    /// must be captured by the caller before any `TabSet` mutation (see `switch_to`'s own doc).
    /// Every non-active tab index must already hold a parked snapshot (`self.parked[index]` is
    /// `Some`): `close` and `open_as_new_tab` are the two places that keep that true for a tab
    /// this never parked before. The `expect` on an always-populated parked slot is an internal
    /// invariant those callers keep, not a thing a user action can trigger.
    #[allow(clippy::expect_used)]
    fn switch_to_parked(&mut self, previous_active: Option<usize>, index: usize) -> Task<Message> {
        self.parked.resize_with(self.tabs.len(), || None);
        let target = self.parked[index]
            .take()
            .expect("every non-active tab holds a parked snapshot");
        self.switch_to(previous_active, index, target)
    }

    /// Parks `previous_active` (if there was one) and restores `target` as `index` -- the shared
    /// second half of `switch_tab` and `open_as_new_tab` (STORY-018.03). Takes the tab being left
    /// as a parameter, captured by the caller before any `TabSet` mutation, rather than reading
    /// `self.tabs.active_index()` here: `TabSet::add` already moves `active` to the tab it just
    /// added, so re-deriving "the tab being left" afterward would see the new tab as already
    /// active and silently skip parking the one actually being left.
    fn switch_to(
        &mut self,
        previous_active: Option<usize>,
        index: usize,
        target: ParkedTab,
    ) -> Task<Message> {
        if let Some(current) = previous_active
            && current != index
        {
            self.parked.resize_with(self.tabs.len(), || None);
            self.parked[current] = Some(self.park_active_tab());
        }
        self.restore_tab(target);
        self.tabs.focus(index);
        self.invalidate_tab_async_state();
        self.activate_tab()
    }

    /// Adds `root` as a brand-new tab and switches into it (STORY-018.03 AC#2/#4) -- never
    /// prompts about the tab being left, same as switching between tabs that already exist.
    /// Callers must already have ruled out `root` being open elsewhere (`existing_tab_for`); the
    /// blank snapshot this restores is immediately superseded once the caller's own open for the
    /// same root finishes, through `show_workspace`'s "replace the active tab" bookkeeping --
    /// `switch_to`'s own rescan of the still-empty tab (via `activate_tab`) is redundant work in
    /// that moment, not a correctness issue.
    pub(crate) fn open_as_new_tab(&mut self, root: PathBuf) -> Task<Message> {
        let previous_active = self.tabs.active_index();
        // Keeps today's sidebar tab showing until the caller's own open (`show_workspace`)
        // decides what it should be for real -- the blank tab has no view preference of its own
        // yet, and a brand-new tab appearing should not itself flip Recent back to Files.
        let left_tab = self.gutters.left_tab;
        let Focused::Added(index) = self.tabs.add(root.clone()) else {
            unreachable!("callers already rule out root being open elsewhere")
        };
        self.parked.resize_with(self.tabs.len(), || None);
        self.switch_to(
            previous_active,
            index,
            ParkedTab {
                left_tab,
                ..ParkedTab::blank(root)
            },
        )
    }

    /// Closes the active tab (STORY-018.03 AC#5): switches to whichever tab `TabSet::close`
    /// leaves active, or returns to Welcome once none remain. The caller
    /// (`MenuAction::CloseCurrent`) already guarded the active tab's own unsaved changes.
    #[allow(clippy::expect_used)]
    pub(crate) fn close_active_tab(&mut self) -> Task<Message> {
        let Some(active) = self.tabs.active_index() else {
            return self.reset_to_welcome();
        };
        let Some(next) = self.tabs.close(active) else {
            return self.reset_to_welcome();
        };
        self.parked.remove(active);
        let target = self.parked[next]
            .take()
            .expect("TabSet::close always leaves a tab with its own parked snapshot active");
        self.restore_tab(target);
        self.invalidate_tab_async_state();
        self.activate_tab()
    }

    /// Closes the tab at `index`, whichever tab is active (STORY-018.04): a tab's own close
    /// button can target any tab, not only the active one, unlike `MenuAction::CloseCurrent`'s
    /// menu/keyboard shortcut. Switching tabs never prompts (doc-008) -- including switching to
    /// `index` on the way to closing it -- so the usual active-tab dirty guard and close path
    /// (`guard_dirty_action`/`close_active_tab`, reached here through `MenuAction::CloseCurrent`)
    /// ends up asking about, and closing, the tab whose button was actually clicked either way:
    /// once `index` is active, `self.current_document()`/`self.has_unsaved_edit()` already read
    /// off it, same as any other guarded action.
    pub(crate) fn close_tab(&mut self, index: usize) -> Task<Message> {
        if index >= self.tabs.len() {
            return Task::none();
        }
        let switch = if self.tabs.active_index() == Some(index) {
            Task::none()
        } else {
            self.switch_tab(index)
        };
        Task::batch([
            switch,
            self.update(Message::MenuAction(MenuAction::CloseCurrent)),
        ])
    }

    /// Whether `index`'s tab holds unsaved editing changes (STORY-018.04 AC#2's dirty marker):
    /// the active tab's own dirtiness lives in `self.edit`, same as `has_unsaved_edit`; any other
    /// tab's lives in its own parked snapshot, same as `first_dirty_parked_tab` reads it.
    pub(crate) fn tab_is_dirty(&self, index: usize) -> bool {
        if self.tabs.active_index() == Some(index) {
            return self.has_unsaved_edit();
        }
        self.parked
            .get(index)
            .and_then(Option::as_ref)
            .is_some_and(|tab| tab.edit.as_ref().is_some_and(EditSession::is_dirty))
    }

    /// Leaves every tab behind and returns to the Welcome screen (STORY-018.03 AC#5: closing the
    /// last tab) -- the same reset `MenuAction::CloseCurrent` always did before tabs existed.
    pub(crate) fn reset_to_welcome(&mut self) -> Task<Message> {
        self.mode = Mode::Welcome;
        self.nav.history.clear();
        self.nav.history_target = None;
        self.find = FindState::default();
        self.nav.cursor = None;
        self.nav.invalidate_pending();
        self.clear_minimap();
        self.edit = None;
        self.editing = false;
        self.edit_border.snap_to(0.0);
        Task::none()
    }

    /// Saves the open folder tabs as the session to restore on next launch (STORY-018.06):
    /// every tab's root in window order, which one is active, and each tab's selected file --
    /// never a document's contents (AC#6). `session::save` itself removes any previously saved
    /// session instead when fewer than two tabs are open (AC#3).
    pub(crate) fn save_session(&self) {
        let active = self.tabs.active_index().unwrap_or(0);
        let selected: Vec<Option<PathBuf>> = (0..self.tabs.len())
            .map(|index| {
                if Some(index) == self.tabs.active_index() {
                    match &self.mode {
                        Mode::Folder { selected, .. } => {
                            selected.as_ref().map(|doc| doc.path.clone())
                        }
                        Mode::Welcome => None,
                    }
                } else {
                    self.parked
                        .get(index)
                        .and_then(|parked| parked.as_ref())
                        .and_then(|parked| parked.selected.as_ref())
                        .map(|doc| doc.path.clone())
                }
            })
            .collect();
        session::save(self.tabs.roots(), active, &selected);
    }

    /// Quits the app (STORY-018.06): the same dirty-tab guard every exit path already used
    /// (`guard_dirty_action`'s `Quit` branch re-guards until every tab has been asked about),
    /// but saves the session right before actually exiting -- the one point every quit path
    /// reaches, once there is nothing left to ask about.
    pub(crate) fn quit(&mut self) -> Task<Message> {
        self.guard_dirty_action(PendingDiscard::Quit)
            .unwrap_or_else(|| {
                self.save_session();
                iced::exit()
            })
    }

    /// Invalidates the generation counters an in-flight open, document load, or content search
    /// for the tab being left is tagged with (doc-009's async-hazard list), so a reply that lands
    /// after this returns cannot land in the newly active tab instead. Shared by every path that
    /// changes which tab is active (STORY-018.03).
    fn invalidate_tab_async_state(&mut self) {
        self.nav.open_generation = self.nav.open_generation.wrapping_add(1);
        self.nav.load_generation = self.nav.load_generation.wrapping_add(1);
        self.nav.content_search_generation = self.nav.content_search_generation.wrapping_add(1);
        self.nav.invalidate_pending();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps_and_clamps_at_both_ends() {
        let mut state = State::blank();
        assert_eq!(state.zoom, 1.0);
        state.zoom_in();
        assert_eq!(state.zoom, 1.1);
        state.zoom_out();
        state.zoom_out();
        assert_eq!(state.zoom, 0.9);
        state.zoom = ZOOM_MAX;
        state.zoom_in();
        assert_eq!(state.zoom, ZOOM_MAX, "zoom in doesn't pass the ceiling");
        state.zoom = ZOOM_MIN;
        state.zoom_out();
        assert_eq!(state.zoom, ZOOM_MIN, "zoom out doesn't pass the floor");
        state.zoom = 1.6;
        state.reset_zoom();
        assert_eq!(state.zoom, 1.0);
    }

    #[test]
    fn invalidating_pending_changes_the_generation() {
        let mut nav = NavState::default();
        let before = nav.generation;
        nav.invalidate_pending();
        assert_ne!(nav.generation, before);
    }

    #[test]
    fn a_requested_path_opens_as_a_file_or_folder_and_a_missing_one_is_refused() {
        let dir = crate::testutil::scratch_dir("recent-for");
        let file = dir.join("a.md");
        std::fs::write(&file, "# a").unwrap();
        let folder = State::recent_for_path(dir.to_path_buf()).expect("a folder opens");
        assert_eq!(
            (folder.kind, folder.path),
            (RecentKind::Folder, dir.to_path_buf())
        );
        let item = State::recent_for_path(file.clone()).expect("a file opens");
        assert_eq!((item.kind, item.path), (RecentKind::File, file));
        assert!(State::recent_for_path(dir.join("gone.md")).is_none());
    }

    #[test]
    fn the_title_carries_a_dirty_marker_only_while_the_buffer_is_unsaved() {
        use iced::widget::text_editor::{Action, Edit, Motion};

        let dir = crate::testutil::scratch_dir("title-dirty");
        let path = dir.join("a.md");
        std::fs::write(&path, "hello").unwrap();
        let doc = Document::open(path.clone()).unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![path.clone()],
            query: String::new(),
            selected: Some(doc),
        };
        assert!(!state.title().starts_with('•'), "clean before editing");

        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Move(Motion::DocumentEnd)));
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        assert!(state.has_unsaved_edit());
        assert!(state.title().starts_with('•'), "title: {:?}", state.title());

        let _ = state.update(Message::EditSaved(
            path,
            "hello!".into(),
            crate::app::message::SavedDocument::ready(Ok(std::time::SystemTime::now())),
        ));
        assert!(!state.has_unsaved_edit());
        assert!(
            !state.title().starts_with('•'),
            "clean again after a successful save: {:?}",
            state.title()
        );
    }

    #[test]
    fn unreadable_folders_are_named_in_a_notice_and_a_clean_scan_has_none() {
        assert!(unreadable_folders_notice(&[]).is_none());
        let one = unreadable_folders_notice(&[PathBuf::from("/notes/private")]).unwrap();
        assert!(
            one.message.contains("“private”") && one.message.contains("Couldn't read the folder")
        );
        let many =
            unreadable_folders_notice(&[PathBuf::from("/a/x"), PathBuf::from("/a/y")]).unwrap();
        assert!(many.message.contains("2 folders") && many.message.contains("“x”"));
    }

    #[test]
    fn opening_a_tree_with_an_unreadable_folder_shows_the_notice() {
        let mut state = State::blank();
        let mut ws = crate::domain::workspace::Workspace::new(PathBuf::from("/notes"), vec![]);
        ws.unreadable = vec![PathBuf::from("/notes/private")];
        let _ = state.show_workspace(ws, crate::app::ViewPolicy::ShowFiles);
        assert!(state.error.as_ref().unwrap().message.contains("“private”"));
        let _ = state.show_workspace(
            crate::domain::workspace::Workspace::new(PathBuf::from("/notes"), vec![]),
            crate::app::ViewPolicy::ShowFiles,
        );
        assert!(state.error.is_none());
    }

    #[test]
    fn showing_a_workspace_starts_a_fresh_git_status_query() {
        let mut state = State::blank();
        state.git = Some(crate::domain::git::GitWorkspaceStatus {
            repo_root: PathBuf::from("/old"),
            workspace_path: PathBuf::from("/old"),
            workspace_prefix: String::new(),
            branch: crate::domain::git::GitHead::Branch("main".into()),
            upstream: None,
            ahead: None,
            behind: None,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicted: 0,
            changed_files: Vec::new(),
        });
        let _ = state.show_workspace(
            crate::domain::workspace::Workspace::new(PathBuf::from("/new"), vec![]),
            crate::app::ViewPolicy::ShowFiles,
        );
        // The old root's status is dropped immediately, not shown under the new workspace's
        // name while a fresh query for it is in flight.
        assert!(state.git.is_none());
        assert!(state.git_loading);
    }

    /// `show_workspace` (reached from `OpenRecent`/`FolderOpened`/`FileDropped`/
    /// `ExternalLinkOpenFolder`, none of which guard against a dirty editing session — issue
    /// #115) must never leave `edit`/`editing` stale, pointing at a document the new
    /// workspace no longer shows, even though it doesn't ask first.
    #[test]
    fn show_workspace_never_leaves_a_stale_editing_session() {
        let mut state = State::blank();
        state.edit = Some(crate::domain::edit::EditSession::new("dirty"));
        let mut edit = state.edit.take().unwrap();
        edit.perform(
            iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Insert('!')),
            std::time::Instant::now(),
        );
        state.edit = Some(edit);
        state.editing = true;
        assert!(state.edit.as_ref().unwrap().is_dirty());
        let _ = state.show_workspace(
            crate::domain::workspace::Workspace::new(PathBuf::from("/other"), vec![]),
            crate::app::ViewPolicy::ShowFiles,
        );
        assert!(state.edit.is_none());
        assert!(!state.editing);
    }

    /// `show_workspace` is also where opening a file or folder for the first time in a session
    /// lands (`finish_open`, reached from a CLI path, Open File/Folder, Recent, or a drop) —
    /// unlike a later in-folder navigation, which goes through `document_loaded` instead. Both
    /// must plan the newly selected document's images and diagrams, or neither ever appears
    /// until the reader happens to select a different file first.
    #[test]
    fn show_workspace_plans_the_selected_documents_diagrams() {
        let dir = crate::testutil::scratch_dir("show-workspace-diagrams");
        let path = dir.join("doc.md");
        std::fs::write(&path, "```mermaid\nflowchart LR\nA --> B\n```").unwrap();
        let mut state = State::blank();
        let workspace = crate::domain::workspace::Workspace::open_file(
            path,
            &crate::domain::walk::ScanRules::default(),
        )
        .unwrap();
        let _ = state.show_workspace(workspace, crate::app::ViewPolicy::ShowFiles);
        assert!(matches!(
            state.diagrams.slot("flowchart LR\nA --> B\n"),
            Some(crate::ui::diagrams::Slot::Loading)
        ));
    }

    /// `State::switch_tab`'s mechanics (STORY-018.02): nothing yet drives `TabSet::add`/`close`
    /// from the open/close flow (STORY-018.03), so these tests seed `tabs`/`parked` directly,
    /// the same invariant that wiring will have to establish -- one tab's state live on
    /// `State`/`NavState`, every other tab's parked at its `TabSet` index.
    mod tab_switching {
        use super::*;
        use crate::app::message::LoadedDocument;
        use crate::domain::document::Document;
        use crate::domain::tabs::Focused;
        use iced::widget::text_editor::{Action, Edit, Motion};

        /// A folder with `a.md` and `b.md`, `a.md` selected -- tab 0, already the one `TabSet`
        /// and `State`'s own fields agree is live.
        fn first_tab(name: &str) -> (State, crate::testutil::ScratchDir) {
            let dir = crate::testutil::scratch_dir(&format!("tab-switch-{name}"));
            std::fs::write(dir.join("a.md"), "# a").unwrap();
            std::fs::write(dir.join("b.md"), "# b").unwrap();
            let mut state = State::blank();
            state.mode = Mode::Folder {
                root: dir.to_path_buf(),
                files: vec![dir.join("a.md"), dir.join("b.md")],
                query: String::new(),
                selected: Document::open(dir.join("a.md")).ok(),
            };
            state.nav.cursor = Some(dir.join("a.md"));
            state.tabs.add(dir.to_path_buf());
            (state, dir)
        }

        /// A tab's snapshot as scanned, but never switched into: `ParkedTab::blank` with its
        /// files filled in, the shape `open_as_new_tab`'s own blank restores before the real
        /// scan supersedes it.
        fn blank_parked_tab(root: PathBuf, files: Vec<PathBuf>) -> ParkedTab {
            ParkedTab {
                files,
                ..ParkedTab::blank(root)
            }
        }

        /// Adds a second tab for `root` to `tabs`/`parked`, with a blank snapshot already
        /// parked at its index -- every non-active `TabSet` index must hold one (nothing
        /// populates it yet outside a test; STORY-018.03 will, from the open flow) -- then
        /// refocuses tab 0 so it's still the one `state.mode`'s fields describe.
        fn second_tab(state: &mut State, root: PathBuf, files: Vec<PathBuf>) -> usize {
            let Focused::Added(index) = state.tabs.add(root.clone()) else {
                panic!("a fresh root always opens a new tab");
            };
            state.parked.resize_with(state.tabs.len(), || None);
            state.parked[index] = Some(blank_parked_tab(root, files));
            state.tabs.focus(0);
            index
        }

        fn make_dirty(state: &mut State) {
            let _ = state.update(Message::StartEdit);
            let _ = state.update(Message::EditorAction(Action::Move(Motion::DocumentEnd)));
            let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        }

        #[test]
        fn switching_away_and_back_round_trips_the_per_tab_fields() {
            let (mut state, dir_a) = first_tab("round-trip");
            let dir_b = crate::testutil::scratch_dir("tab-switch-round-trip-b");
            std::fs::write(dir_b.join("c.md"), "# c").unwrap();
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), vec![dir_b.join("c.md")]);

            state.nav.expanded.insert(dir_a.to_path_buf());
            state.nav.scroll_y = 42.0;
            state.nav.history.visit(dir_a.join("a.md"));
            state.gutters.left_tab = LeftTab::Recent;
            state.document_view = DocumentView::Source;
            let original_selected = match &state.mode {
                Mode::Folder { selected, .. } => selected.as_ref().map(|doc| doc.path.clone()),
                Mode::Welcome => None,
            };

            let _ = state.switch_tab(index_b);
            assert_eq!(state.tabs.active_index(), Some(index_b));
            assert!(
                matches!(&state.mode, Mode::Folder { selected: None, .. }),
                "tab b was never given a selection, so switching to it shows none"
            );
            assert_eq!(
                state.nav.cursor, None,
                "tab b starts with its own blank cursor"
            );
            assert_eq!(
                state.gutters.left_tab,
                LeftTab::Files,
                "tab b's own default left tab"
            );

            let _ = state.switch_tab(0);
            assert_eq!(state.tabs.active_index(), Some(0));
            let restored_selected = match &state.mode {
                Mode::Folder { selected, .. } => selected.as_ref().map(|doc| doc.path.clone()),
                Mode::Welcome => None,
            };
            assert_eq!(
                restored_selected, original_selected,
                "AC1: selected document"
            );
            assert!(
                state.nav.expanded.contains(&dir_a.to_path_buf()),
                "AC1: expanded folders"
            );
            assert_eq!(
                state.nav.cursor,
                Some(dir_a.join("a.md")),
                "AC1: tree cursor"
            );
            assert_eq!(state.nav.scroll_y, 42.0, "AC1: scroll position");
            assert!(state.nav.history.current().is_some(), "AC1: history");
            assert_eq!(state.gutters.left_tab, LeftTab::Recent, "AC1: left tab");
            assert_eq!(
                state.document_view,
                DocumentView::Source,
                "AC1: document view"
            );
        }

        #[test]
        fn a_dirty_edit_and_its_undo_history_survive_a_switch_with_no_prompt() {
            let (mut state, _dir_a) = first_tab("dirty-survives");
            let dir_b = crate::testutil::scratch_dir("tab-switch-dirty-survives-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            make_dirty(&mut state);
            assert!(state.has_unsaved_edit());
            assert!(state.edit.as_ref().unwrap().can_undo());
            let dirty_text = state.edit.as_ref().unwrap().text();

            let _ = state.switch_tab(index_b);
            assert!(
                state.menus.dialog.is_none(),
                "AC2: switching tabs never opens the discard-changes dialog"
            );

            let _ = state.switch_tab(0);
            assert!(state.menus.dialog.is_none());
            assert!(state.has_unsaved_edit(), "AC2: the dirty edit survived");
            assert_eq!(state.edit.as_ref().unwrap().text(), dirty_text);
            assert!(
                state.edit.as_ref().unwrap().can_undo(),
                "AC2: its undo history survived"
            );
        }

        #[test]
        fn git_status_search_query_and_find_state_never_leak_between_tabs() {
            let (mut state, dir_a) = first_tab("isolation");
            let dir_b = crate::testutil::scratch_dir("tab-switch-isolation-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());

            state.git = Some(crate::domain::git::GitWorkspaceStatus {
                repo_root: dir_a.to_path_buf(),
                workspace_path: dir_a.to_path_buf(),
                workspace_prefix: String::new(),
                branch: crate::domain::git::GitHead::Branch("main".to_string()),
                upstream: None,
                ahead: None,
                behind: None,
                staged: 0,
                unstaged: 0,
                untracked: 0,
                conflicted: 0,
                changed_files: Vec::new(),
            });
            state.nav.content_query = "needle".to_string();
            state.nav.content_matches = vec![dir_a.join("a.md")];
            state.find.visible = true;
            state.find.query = "needle".to_string();

            let _ = state.switch_tab(index_b);
            assert!(
                state.git.is_none(),
                "AC3: a fresh tab has no borrowed git status"
            );
            assert_eq!(state.nav.content_query, "", "AC3: no borrowed search query");
            assert!(state.nav.content_matches.is_empty());
            assert!(!state.find.visible, "AC3: no borrowed find state");
            assert_eq!(state.find.query, "");

            let _ = state.switch_tab(0);
            assert!(state.git.is_some(), "AC3: tab a's own git status came back");
            assert_eq!(state.nav.content_query, "needle");
            assert_eq!(state.find.query, "needle");
        }

        #[test]
        fn a_late_document_load_tagged_for_the_parked_tab_is_dropped() {
            let (mut state, dir_a) = first_tab("stale-load");
            let dir_b = crate::testutil::scratch_dir("tab-switch-stale-load-b");
            std::fs::write(dir_b.join("c.md"), "# c").unwrap();
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), vec![dir_b.join("c.md")]);

            // A file load for tab a's "b.md" starts, then the user switches to tab b before it
            // finishes.
            let _ = state.update(Message::FileSelected(dir_a.join("b.md")));
            let stale_generation = state.nav.load_generation;
            let _ = state.switch_tab(index_b);
            assert_ne!(
                state.nav.load_generation, stale_generation,
                "AC4: switching invalidates the generation the in-flight load was tagged with"
            );

            let loaded = LoadedDocument::ready(Ok(Document::open(dir_a.join("b.md")).unwrap()));
            let _ = state.update(Message::DocumentLoaded(stale_generation, loaded));
            assert!(
                matches!(&state.mode, Mode::Folder { selected: None, .. }),
                "AC4: the stale reply for the parked tab never touched the active one"
            );
        }

        #[test]
        fn activating_a_tab_rescans_refreshes_git_and_reloads_a_changed_document() {
            let (mut state, _dir_a) = first_tab("activate");
            let dir_b = crate::testutil::scratch_dir("tab-switch-activate-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            // Backdate the in-memory document so `reload_poll` (inside `activate_tab`) sees the
            // file on disk as newer once we switch back to it (AC5).
            if let Mode::Folder {
                selected: Some(doc),
                ..
            } = &mut state.mode
            {
                doc.note_written(std::time::SystemTime::UNIX_EPOCH);
            }

            let _ = state.switch_tab(index_b);
            let _ = state.switch_tab(0);
            assert!(state.nav.scan_in_flight, "AC5: the folder is rescanned");
            assert!(state.git_loading, "AC5: git status is refreshed");
            assert!(
                state.nav.reload_in_flight,
                "AC5: the changed open document is reloaded"
            );
        }

        #[test]
        fn activating_a_tab_never_reloads_over_an_unsaved_edit() {
            let (mut state, _dir_a) = first_tab("activate-dirty");
            let dir_b = crate::testutil::scratch_dir("tab-switch-activate-dirty-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            make_dirty(&mut state);

            let _ = state.switch_tab(index_b);
            let _ = state.switch_tab(0);
            assert!(
                !state.nav.reload_in_flight,
                "AC5: a dirty buffer is never overwritten by a reload"
            );
            assert!(state.has_unsaved_edit());
        }

        /// A dirty edit session, detached from any tab -- for parking directly onto a
        /// non-active tab without switching into it first (STORY-018.04).
        fn dirty_edit_session() -> crate::domain::edit::EditSession {
            let mut edit = crate::domain::edit::EditSession::new("original");
            edit.perform(Action::Edit(Edit::Insert('!')), std::time::Instant::now());
            assert!(edit.is_dirty());
            edit
        }

        #[test]
        fn closing_a_clean_non_active_tab_through_close_tab_closes_it_directly() {
            let (mut state, _dir_a) = first_tab("close-clean");
            let dir_b = crate::testutil::scratch_dir("tab-switch-close-clean-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());

            let _ = state.close_tab(index_b);

            assert_eq!(
                state.tabs.len(),
                1,
                "STORY-018.04 AC2: its own close button closes a clean non-active tab directly"
            );
            assert_eq!(
                state.tabs.active_index(),
                Some(0),
                "the tab that was already active is untouched"
            );
            assert!(state.menus.dialog.is_none());
        }

        #[test]
        fn closing_a_dirty_non_active_tab_prompts_about_that_tabs_own_document() {
            let (mut state, _dir_a) = first_tab("close-dirty");
            let dir_b = crate::testutil::scratch_dir("tab-switch-close-dirty-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            state.parked[index_b].as_mut().unwrap().edit = Some(dirty_edit_session());
            state.parked[index_b].as_mut().unwrap().editing = true;
            assert!(
                state.tab_is_dirty(index_b),
                "setup: the parked tab is dirty"
            );

            let _ = state.close_tab(index_b);

            assert_eq!(
                state.tabs.len(),
                2,
                "STORY-018.04 AC2: not closed until the prompt resolves, same as a dirty active tab"
            );
            assert_eq!(
                state.menus.dialog,
                Some(Dialog::DiscardEditChanges),
                "AC2: its own close button prompts about its own document"
            );
            assert_eq!(
                state.tabs.active_index(),
                Some(index_b),
                "switched to the tab being closed first, so the prompt reads off its document"
            );
            assert_eq!(
                state.nav.pending_discard,
                Some(PendingDiscard::CloseCurrent)
            );
        }

        #[test]
        fn close_tab_on_an_out_of_range_index_is_a_no_op() {
            let (mut state, _dir_a) = first_tab("close-oob");
            let _ = state.close_tab(5);
            assert_eq!(state.tabs.len(), 1);
            assert_eq!(state.tabs.active_index(), Some(0));
        }

        #[test]
        fn tab_is_dirty_reads_the_active_tabs_live_edit_session() {
            let (mut state, _dir_a) = first_tab("dirty-check-active");
            let dir_b = crate::testutil::scratch_dir("tab-switch-dirty-check-active-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            make_dirty(&mut state);

            assert!(
                state.tab_is_dirty(0),
                "AC2: the active tab's dirty marker reads `self.edit` directly"
            );
            assert!(!state.tab_is_dirty(index_b));
        }

        #[test]
        fn tab_is_dirty_reads_a_non_active_tabs_parked_edit_session() {
            let (mut state, _dir_a) = first_tab("dirty-check-parked");
            let dir_b = crate::testutil::scratch_dir("tab-switch-dirty-check-parked-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            state.parked[index_b].as_mut().unwrap().edit = Some(dirty_edit_session());

            assert!(
                state.tab_is_dirty(index_b),
                "AC2: a non-active tab's dirty marker reads its own parked edit session"
            );
            assert!(!state.tab_is_dirty(0), "tab a has no edit session at all");
        }

        #[test]
        fn next_and_previous_tab_wrap_around_through_every_tab() {
            let (mut state, _dir_a) = first_tab("cycle-wrap");
            let dir_b = crate::testutil::scratch_dir("tab-switch-cycle-wrap-b");
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), Vec::new());
            let dir_c = crate::testutil::scratch_dir("tab-switch-cycle-wrap-c");
            let index_c = second_tab(&mut state, dir_c.to_path_buf(), Vec::new());
            assert_eq!(state.tabs.active_index(), Some(0));

            let _ = state.switch_to_next_tab();
            assert_eq!(state.tabs.active_index(), Some(index_b), "AC1: 0 -> 1");
            let _ = state.switch_to_next_tab();
            assert_eq!(state.tabs.active_index(), Some(index_c), "AC1: 1 -> 2");
            let _ = state.switch_to_next_tab();
            assert_eq!(state.tabs.active_index(), Some(0), "AC1: 2 wraps to 0");

            let _ = state.switch_to_previous_tab();
            assert_eq!(
                state.tabs.active_index(),
                Some(index_c),
                "AC1: 0 wraps to 2"
            );
            let _ = state.switch_to_previous_tab();
            assert_eq!(state.tabs.active_index(), Some(index_b), "AC1: 2 -> 1");
        }

        /// Switching with `switch_to_next_tab`/`switch_to_previous_tab` must park and restore
        /// exactly like `switch_tab`, not just move `TabSet`'s own active index -- otherwise the
        /// document shown would lag a tab behind the strip's own highlighted tab.
        #[test]
        fn next_and_previous_tab_park_and_restore_the_same_as_switch_tab() {
            let (mut state, _dir_a) = first_tab("cycle-park-restore");
            let dir_b = crate::testutil::scratch_dir("tab-switch-cycle-park-restore-b");
            std::fs::write(dir_b.join("c.md"), "# c").unwrap();
            let index_b = second_tab(&mut state, dir_b.to_path_buf(), vec![dir_b.join("c.md")]);

            let _ = state.switch_to_next_tab();
            assert_eq!(state.tabs.active_index(), Some(index_b));
            match &state.mode {
                Mode::Folder { root, files, .. } => {
                    assert_eq!(root, &dir_b.to_path_buf());
                    assert_eq!(files, &vec![dir_b.join("c.md")]);
                }
                Mode::Welcome => panic!(
                    "tab b's own parked snapshot was restored, not just the active index moved"
                ),
            }

            let _ = state.switch_to_previous_tab();
            assert_eq!(state.tabs.active_index(), Some(0));
            assert!(
                matches!(
                    &state.mode,
                    Mode::Folder {
                        selected: Some(_),
                        ..
                    }
                ),
                "tab a's own selection came back"
            );
        }

        #[test]
        fn next_and_previous_tab_do_nothing_with_one_folder_open() {
            let (mut state, _dir_a) = first_tab("cycle-single");
            assert_eq!(state.tabs.len(), 1);

            let _ = state.switch_to_next_tab();
            assert_eq!(
                state.tabs.active_index(),
                Some(0),
                "AC3: no-op with one tab"
            );
            let _ = state.switch_to_previous_tab();
            assert_eq!(
                state.tabs.active_index(),
                Some(0),
                "AC3: no-op with one tab"
            );
        }
    }

    /// `State::begin_session_restore`/`continue_session_restore`'s chain (STORY-018.06):
    /// `domain::session` itself (and its own filtering -- AC#2/#5) is covered at the domain
    /// layer in `domain::session::tests`; these drive the `State`-level wiring that opens each
    /// restored tab in turn and, once the queue empties, the launch path (AC#1/#4).
    mod session_restore {
        use super::*;
        use crate::domain::session::RestoredTab;

        /// Runs every pending open to completion, synchronously (`complete_pending_open`),
        /// including each one `continue_session_restore` queues up behind it as the previous
        /// one finishes -- bounded so a bug that never clears `nav.opening` fails the test
        /// instead of looping forever.
        fn drain_session_restore(state: &mut State) {
            for _ in 0..8 {
                if state.nav.opening.is_none() {
                    return;
                }
                state.complete_pending_open();
            }
            panic!("session restore did not finish within 8 opens");
        }

        #[test]
        fn restoring_two_tabs_keeps_their_order_active_tab_and_selected_files() {
            let dir_a = crate::testutil::scratch_dir("session-restore-a");
            std::fs::write(dir_a.join("a.md"), "# a").unwrap();
            let dir_b = crate::testutil::scratch_dir("session-restore-b");
            std::fs::write(dir_b.join("b.md"), "# b").unwrap();
            let mut state = State::blank();

            let tabs = VecDeque::from(vec![
                RestoredTab {
                    root: dir_a.to_path_buf(),
                    selected: Some(dir_a.join("a.md")),
                },
                RestoredTab {
                    root: dir_b.to_path_buf(),
                    selected: None,
                },
            ]);
            let _ = state.begin_session_restore(tabs, 1);
            drain_session_restore(&mut state);

            // `Workspace::open_folder` canonicalizes `root` and `selected` before they land in
            // `TabSet`/`Document` (`recent::absolute`, matching the long-path/short-name form
            // Windows' own `std::fs::canonicalize` returns) -- expected values go through the
            // same function so the comparison isn't tied to the platform's own path spelling.
            let canon_a = recent::absolute(&dir_a);
            let canon_b = recent::absolute(&dir_b);
            assert!(state.session_restore.is_none(), "the restore finished");
            assert_eq!(
                state.tabs.roots().to_vec(),
                vec![canon_a.clone(), canon_b.clone()]
            );
            assert_eq!(
                state.tabs.active_index(),
                Some(1),
                "AC#1: the saved session's active tab is restored"
            );
            assert!(
                matches!(&state.mode, Mode::Folder { root, .. } if root == &canon_b),
                "AC#1: the active tab's own root is on screen"
            );
            let parked_a_selected = state.parked[0]
                .as_ref()
                .and_then(|parked| parked.selected.as_ref())
                .map(|doc| doc.path.clone());
            assert_eq!(
                parked_a_selected,
                Some(recent::absolute(&dir_a.join("a.md"))),
                "AC#1: tab a's selected file came back too, parked since it isn't active"
            );
        }

        /// AC#4: a path given at launch is opened or focused by the normal
        /// `open_workspace_guarded` rules only once every restored tab is in place -- here it
        /// names a file inside a tab the session also restores, so it must *focus* that tab
        /// rather than add a second one for the same folder.
        #[test]
        fn a_launch_path_inside_a_restored_tab_focuses_it_once_the_restore_finishes() {
            let dir_a = crate::testutil::scratch_dir("session-restore-launch-a");
            std::fs::write(dir_a.join("a.md"), "# a").unwrap();
            let dir_b = crate::testutil::scratch_dir("session-restore-launch-b");
            std::fs::write(dir_b.join("b.md"), "# b").unwrap();
            let mut state = State::blank();

            // The saved session had tab b active; the launch path points at tab a instead.
            state.pending_launch = Some(OpenRequest::file(&dir_a.join("a.md")));
            let tabs = VecDeque::from(vec![
                RestoredTab {
                    root: dir_a.to_path_buf(),
                    selected: None,
                },
                RestoredTab {
                    root: dir_b.to_path_buf(),
                    selected: None,
                },
            ]);
            let _ = state.begin_session_restore(tabs, 1);
            drain_session_restore(&mut state);

            assert!(
                state.pending_launch.is_none(),
                "the launch path was drained"
            );
            assert_eq!(
                state.tabs.len(),
                2,
                "the launch path focuses, not re-adds, tab a"
            );
            assert_eq!(
                state.tabs.active_index(),
                Some(0),
                "AC#4: the launch path's own tab ends up focused, overriding the session's"
            );
            let expected_selection = recent::absolute(&dir_a.join("a.md"));
            assert!(matches!(
                &state.mode,
                Mode::Folder { selected: Some(doc), .. } if doc.path == expected_selection
            ));
        }

        /// A defensive case, not one of the saved-session AC's own scenarios (`domain::session`
        /// already filters a folder that is gone by the time it saves -- AC#2/#5): a race where
        /// a restored folder vanishes between `session::load` and the async open actually
        /// running. `finish_open` calls `continue_session_restore` unconditionally, Ok or Err,
        /// so the rest of the queue still opens instead of the restore silently stalling.
        #[test]
        fn a_restored_folder_that_fails_to_open_does_not_stall_the_rest_of_the_queue() {
            let gone = crate::testutil::scratch_dir("session-restore-gone");
            let missing_root = gone.join("not-here-anymore");
            let dir_b = crate::testutil::scratch_dir("session-restore-gone-b");
            std::fs::write(dir_b.join("b.md"), "# b").unwrap();
            let mut state = State::blank();

            let tabs = VecDeque::from(vec![
                RestoredTab {
                    root: missing_root,
                    selected: None,
                },
                RestoredTab {
                    root: dir_b.to_path_buf(),
                    selected: None,
                },
            ]);
            let _ = state.begin_session_restore(tabs, 1);
            drain_session_restore(&mut state);

            assert!(state.session_restore.is_none());
            assert_eq!(
                state.tabs.roots().to_vec(),
                vec![recent::absolute(&dir_b)],
                "the folder that failed to open never became a tab"
            );
            assert_eq!(state.tabs.active_index(), Some(0));
        }
    }
}
