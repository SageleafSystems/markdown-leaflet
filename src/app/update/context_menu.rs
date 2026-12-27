// SPDX-License-Identifier: GPL-3.0-or-later
//! Right-click menus: what each target offers, and dispatching a choice.
//!
//! A new menu is a `ContextTarget` variant plus a builder below; views open
//! it by wrapping an element in `ui::context_area::ContextArea`.

use crate::actions::MenuAction;
use crate::app::{ContextEntry, ContextMenu, ContextTarget, Message, State};
use crate::config::{AppearanceChoice, FontChoice};
use crate::domain::create;
use crate::domain::edit::EditSession;
use crate::domain::editors::EDITORS;
use crate::domain::folder::NavLayout;
use crate::domain::stats::StatsFormat;
use crate::ui::diagrams::{DiagramMenu, Slot as DiagramSlot};
use crate::ui::images::{ImageTarget, Loaded};
use crate::ui::{anchor_area, icons};
use iced::Task;
use iced::widget::{image, markdown};
use std::path::PathBuf;

impl State {
    pub(crate) fn update_context_menu(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ContextLinkPressed(uri) => {
                self.menus.context_link = Some(uri);
                Task::none()
            }
            Message::ContextImagePressed(target) => {
                self.menus.context_image = Some(target);
                Task::none()
            }
            Message::ContextDiagramPressed(menu) => {
                self.menus.context_diagram = Some(menu);
                Task::none()
            }
            Message::OpenContextMenu(target, position) => {
                let link = self.menus.context_link.take();
                let image = self.menus.context_image.take();
                let diagram = self.menus.context_diagram.take();
                let root = self.root().map(PathBuf::from);
                let in_nav = matches!(
                    target,
                    ContextTarget::NavFile(_)
                        | ContextTarget::NavFolder(_)
                        | ContextTarget::NavBlank
                );
                let mut entries = match (target, image, diagram) {
                    (ContextTarget::NavFile(path), ..) => file_entries(path),
                    (ContextTarget::NavFolder(path), ..) => {
                        let blocker = create::folder_blocker(&path);
                        folder_entries(path, blocker)
                    }
                    (ContextTarget::NavBlank, ..) => match root {
                        Some(root) => new_entries(root),
                        None => return Task::none(),
                    },
                    (ContextTarget::Preview, Some(image_target), _) => {
                        let loaded = self.images.loaded(&image_target).cloned();
                        image_entries(image_target, loaded)
                    }
                    (ContextTarget::Preview, None, Some(diagram_menu)) => {
                        let handle = match self.diagrams.slot(&diagram_menu.source) {
                            Some(DiagramSlot::Ready(handle)) => Some(handle.clone()),
                            _ => None,
                        };
                        diagram_entries(diagram_menu, handle)
                    }
                    // The one surface serves View Source and Edit; only the former has a menu.
                    (ContextTarget::Preview, None, None) if self.editing => return Task::none(),
                    (ContextTarget::Preview, None, None) => preview_entries(
                        link,
                        self.selected_text().is_some(),
                        !self.leaves.is_empty() || self.showing_editor(),
                        self.current_document().map(|doc| doc.path.clone()),
                        self.config.preview.load_remote_images,
                    ),
                };
                // Every menu in the file nav can switch tree/list (issue #123) and turn text files
                // (issue #79) or images (STORY-054) on or off.
                if in_nav {
                    entries.push(ContextEntry::Divider);
                    entries.extend(layout_entries(self.nav.layout));
                    entries.push(ContextEntry::Divider);
                    entries.push(show_text_entry(self.config.files.show_text));
                    entries.push(show_images_entry(self.config.files.show_images));
                }
                self.menus.context = Some(ContextMenu {
                    position,
                    anchor_right: None,
                    entries,
                });
                Task::none()
            }
            Message::OpenFileOrFolderDropdown(bounds) => {
                self.menus.context = Some(dropdown(bounds, open_entries()));
                Task::none()
            }
            Message::PluginStatusMenuRequested(element, current, bounds) => {
                self.menus.context =
                    Some(dropdown(bounds, plugin_status_entries(element, current)));
                Task::none()
            }
            Message::OpenDocumentActionsDropdown(bounds) => {
                let Some(doc) = self.current_document() else {
                    return Task::none();
                };
                let session = self.edit.as_ref();
                let entries = document_entries(
                    DocumentActionState {
                        editing: self.editing,
                        dirty: session.is_some_and(EditSession::is_dirty),
                        can_undo: session.is_some_and(EditSession::can_undo),
                        can_redo: session.is_some_and(EditSession::can_redo),
                    },
                    doc.path.clone(),
                );
                self.menus.context = Some(dropdown(bounds, entries));
                Task::none()
            }
            Message::OpenNavLayoutDropdown(bounds) => {
                let mut entries = layout_entries(self.nav.layout);
                entries.push(ContextEntry::Divider);
                entries.push(exclude_patterns_entry());
                self.menus.context = Some(dropdown(bounds, entries));
                Task::none()
            }
            Message::OpenNewDropdown(bounds) => {
                if let Some(root) = self.root().map(PathBuf::from) {
                    self.menus.context = Some(dropdown(bounds, new_entries(root)));
                }
                Task::none()
            }
            Message::OpenFontDropdown(bounds) => {
                self.menus.context = Some(dropdown(bounds, font_entries(self.config.preview.font)));
                Task::none()
            }
            Message::OpenThemeDropdown(bounds) => {
                self.menus.context = Some(dropdown(
                    bounds,
                    theme_entries(self.config.theme.appearance),
                ));
                Task::none()
            }
            Message::OpenEditorDropdown(bounds) => {
                self.menus.context = Some(dropdown(bounds, editor_entries()));
                Task::none()
            }
            Message::OpenGitMenu(bounds) => {
                self.menus.context = Some(dropdown(bounds, git_menu_entries(self)));
                Task::none()
            }
            Message::OpenMetricsFormatDropdown(bounds) => {
                self.menus.context = Some(dropdown(
                    bounds,
                    metrics_format_entries(self.menus.stats_format),
                ));
                Task::none()
            }
            Message::ContextMenuPick(index) => {
                let chosen = self.menus.context.take().and_then(|menu| {
                    match menu.entries.into_iter().nth(index)? {
                        ContextEntry::Item { message, .. } => message,
                        ContextEntry::Divider => None,
                    }
                });
                match chosen {
                    Some(message) => self.update(message),
                    None => Task::none(),
                }
            }
            Message::ContextMenuInert => Task::none(),
            Message::DismissContextMenu => {
                self.menus.context = None;
                self.menus.context_link = None;
                self.menus.context_image = None;
                self.menus.context_diagram = None;
                Task::none()
            }
            _ => unreachable!("context menu messages are routed by State::update"),
        }
    }
}

fn item(
    label: &'static str,
    icon: &'static str,
    shortcut: Option<&'static str>,
    message: Option<Message>,
) -> ContextEntry {
    ContextEntry::Item {
        label: label.into(),
        icon: Some(icon),
        shortcut,
        checked: false,
        message,
        info: None,
        destructive: false,
    }
}

/// A destructive row with no disabled/blocked state, such as a file's unblocked Move to Trash.
fn destructive_item(
    label: &'static str,
    icon: &'static str,
    shortcut: Option<&'static str>,
    message: Option<Message>,
) -> ContextEntry {
    ContextEntry::Item {
        label: label.into(),
        icon: Some(icon),
        shortcut,
        checked: false,
        message,
        info: None,
        destructive: true,
    }
}

/// The "Include Text Files" row at the foot of the nav menus (issue #79): the checkmark, not
/// the label, shows whether text files are listed.
fn show_text_entry(shown: bool) -> ContextEntry {
    ContextEntry::Item {
        label: "Include Text Files (.txt)".into(),
        // No icon: a row only draws its checkmark in the icon's place.
        icon: None,
        shortcut: None,
        checked: shown,
        message: Some(Message::ToggleShowTextFiles),
        info: None,
        destructive: false,
    }
}

/// The "Include Images" row at the foot of the nav menus (STORY-054): the checkmark, not the
/// label, shows whether image files are listed.
fn show_images_entry(shown: bool) -> ContextEntry {
    ContextEntry::Item {
        label: "Include Images".into(),
        // No icon: a row only draws its checkmark in the icon's place.
        icon: None,
        shortcut: None,
        checked: shown,
        message: Some(Message::ToggleShowImages),
        info: None,
        destructive: false,
    }
}

/// Rows that create something new in `dir`.
fn new_entries(dir: PathBuf) -> Vec<ContextEntry> {
    vec![
        item(
            "New Markdown File",
            icons::FILE,
            None,
            Some(Message::NewMarkdownFile(dir.clone())),
        ),
        item(
            "New Folder",
            icons::FOLDER,
            None,
            Some(Message::NewFolder(dir)),
        ),
    ]
}

fn reveal_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "Show in Finder"
    } else if cfg!(target_os = "windows") {
        "Show in Explorer"
    } else {
        "Show in File Manager"
    }
}

/// A Rename or Trash row that is disabled, with an explanation, when `blocker` holds one.
fn change_item(
    label: &'static str,
    icon: &'static str,
    shortcut: &'static str,
    message: Message,
    blocker: Option<&String>,
    destructive: bool,
) -> ContextEntry {
    ContextEntry::Item {
        label: label.into(),
        icon: Some(icon),
        shortcut: Some(shortcut),
        checked: false,
        message: blocker.is_none().then_some(message),
        info: blocker.cloned().map(Into::into),
        destructive,
    }
}

/// The menu for a right-clicked folder row. Renaming and trashing it are offered only when it
/// holds nothing but Markdown; `blocker` says why not.
fn folder_entries(path: PathBuf, blocker: Option<String>) -> Vec<ContextEntry> {
    let mut entries = new_entries(path.clone());
    entries.extend([
        ContextEntry::Divider,
        item(
            reveal_label(),
            icons::FOLDER,
            None,
            Some(Message::RevealInFileManager(path.clone())),
        ),
        item(
            "Copy Path",
            icons::COPY,
            None,
            Some(Message::CopyPath(path.clone())),
        ),
        item(
            "Copy Relative Path",
            icons::COPY,
            None,
            Some(Message::CopyRelativePath(path.clone())),
        ),
        ContextEntry::Divider,
        change_item(
            "Rename…",
            icons::EDIT,
            "F2",
            Message::RenameItem(path.clone()),
            blocker.as_ref(),
            false,
        ),
        change_item(
            "Move to Trash",
            icons::TRASH,
            "Delete",
            Message::DeleteItem(path),
            blocker.as_ref(),
            true,
        ),
    ]);
    entries
}

/// The menu for a right-clicked file row.
fn file_entries(path: PathBuf) -> Vec<ContextEntry> {
    vec![
        item(
            reveal_label(),
            icons::FOLDER,
            None,
            Some(Message::RevealInFileManager(path.clone())),
        ),
        ContextEntry::Divider,
        item(
            "Open in New Window",
            icons::SIDEBAR,
            None,
            Some(Message::OpenInNewWindow(path.clone())),
        ),
        item(
            "Open with Default App",
            icons::EXTERNAL,
            None,
            Some(Message::OpenExternally(path.clone())),
        ),
        ContextEntry::Divider,
        item(
            "Rename…",
            icons::EDIT,
            Some("F2"),
            Some(Message::RenameItem(path.clone())),
        ),
        item(
            "Copy Path",
            icons::COPY,
            None,
            Some(Message::CopyPath(path.clone())),
        ),
        item(
            "Copy Relative Path",
            icons::COPY,
            None,
            Some(Message::CopyRelativePath(path.clone())),
        ),
        ContextEntry::Divider,
        destructive_item(
            "Move to Trash",
            icons::TRASH,
            Some("Delete"),
            Some(Message::DeleteItem(path)),
        ),
    ]
}

/// The combined Open button's right-click dropdown: the two choices its left-click collapses.
fn open_entries() -> Vec<ContextEntry> {
    vec![
        ContextEntry::Item {
            label: "Open File…".into(),
            icon: Some(icons::FILE),
            shortcut: None,
            checked: false,
            message: Some(Message::OpenFileClicked),
            info: None,
            destructive: false,
        },
        ContextEntry::Item {
            label: "Open Folder…".into(),
            icon: Some(icons::FOLDER),
            shortcut: None,
            checked: false,
            message: Some(Message::OpenFolderClicked),
            info: None,
            destructive: false,
        },
    ]
}

/// What the document-actions dropdown needs to know about the editing session.
#[derive(Debug, Clone, Copy)]
struct DocumentActionState {
    editing: bool,
    dirty: bool,
    can_undo: bool,
    can_redo: bool,
}

/// The document-actions button's dropdown (issue #124): the editing commands, each enabled only
/// when it can act, then the ways to copy the document's path or source.
fn document_entries(state: DocumentActionState, path: PathBuf) -> Vec<ContextEntry> {
    let when = |enabled: bool, message: Message| enabled.then_some(message);
    vec![
        item(
            if state.editing {
                "Stop Editing"
            } else {
                "Edit Document"
            },
            icons::EDIT,
            Some(if state.editing { "Esc" } else { "E" }),
            Some(if state.editing {
                Message::ExitEdit
            } else {
                Message::StartEdit
            }),
        ),
        item(
            "Save",
            icons::SAVE,
            Some("Ctrl/⌘S"),
            when(state.dirty, Message::SaveEdit),
        ),
        item(
            "Undo",
            icons::UNDO,
            Some("Ctrl/⌘Z"),
            when(state.can_undo, Message::UndoEdit),
        ),
        item(
            "Redo",
            icons::REDO,
            Some("Ctrl/⌘⇧Z"),
            when(state.can_redo, Message::RedoEdit),
        ),
        ContextEntry::Divider,
        item(
            "Copy Path",
            icons::COPY,
            None,
            Some(Message::CopyPath(path.clone())),
        ),
        item(
            "Copy Relative Path",
            icons::COPY,
            None,
            Some(Message::CopyRelativePath(path)),
        ),
        item(
            "Copy Markdown Source",
            icons::CODE,
            None,
            Some(Message::CopySource),
        ),
    ]
}

/// The Files tab's dropdown: tree or list, the current one checked (issue #123).
fn layout_entries(current: NavLayout) -> Vec<ContextEntry> {
    [
        (NavLayout::Tree, "View as Tree"),
        (NavLayout::List, "View as List"),
    ]
    .into_iter()
    .map(|(layout, label)| ContextEntry::Item {
        label: label.into(),
        icon: None,
        shortcut: None,
        checked: layout == current,
        message: Some(Message::SetNavLayout(layout)),
        info: None,
        destructive: false,
    })
    .collect()
}

/// Opens the excluded file/folder patterns dialog (issue #125), from the Files tab's own
/// right-click dropdown.
fn exclude_patterns_entry() -> ContextEntry {
    ContextEntry::Item {
        label: "Excluded Files and Folders…".into(),
        icon: Some(icons::FILTER),
        shortcut: None,
        checked: false,
        message: Some(Message::OpenExcludeDialog),
        info: None,
        destructive: false,
    }
}

/// A menu hung beneath the control at `bounds`.
fn dropdown(bounds: iced::Rectangle, entries: Vec<ContextEntry>) -> ContextMenu {
    ContextMenu {
        position: anchor_area::dropdown_origin(bounds),
        anchor_right: Some(bounds.x + bounds.width),
        entries,
    }
}

/// Right-click on a `.xit` status run: one row per status, checked on whichever is current, so
/// a status can be set directly instead of cycled to (task #69).
fn plugin_status_entries(element: usize, current: crate::plugin::StatusKind) -> Vec<ContextEntry> {
    use crate::plugin::StatusKind;
    [
        (StatusKind::Open, "Open"),
        (StatusKind::Ongoing, "Ongoing"),
        (StatusKind::Checked, "Checked"),
        (StatusKind::Obsolete, "Obsolete"),
        (StatusKind::InQuestion, "In question"),
    ]
    .into_iter()
    .map(|(status, label)| ContextEntry::Item {
        label: label.into(),
        icon: None,
        shortcut: None,
        checked: status == current,
        message: Some(Message::PluginStatusSet(element, status)),
        info: None,
        destructive: false,
    })
    .collect()
}

/// The toolbar's Open With dropdown: one row per editor.
fn editor_entries() -> Vec<ContextEntry> {
    EDITORS
        .iter()
        .map(|editor| ContextEntry::Item {
            label: editor.name.into(),
            icon: None,
            shortcut: None,
            checked: false,
            message: Some(Message::OpenWith(editor.clone())),
            info: None,
            destructive: false,
        })
        .collect()
}

/// The toolbar's Font dropdown: one row per preview font, the current one checked.
fn font_entries(current: FontChoice) -> Vec<ContextEntry> {
    FontChoice::ALL
        .into_iter()
        .map(|choice| ContextEntry::Item {
            label: format!("{} · {}", choice.label(), choice.family()).into(),
            icon: None,
            shortcut: None,
            checked: choice == current,
            message: Some(Message::MenuAction(MenuAction::PreviewFont(choice))),
            info: None,
            destructive: false,
        })
        .collect()
}

/// The toolbar's Theme dropdown: one row per appearance, the current one checked.
fn theme_entries(current: AppearanceChoice) -> Vec<ContextEntry> {
    AppearanceChoice::ALL
        .into_iter()
        .map(|choice| ContextEntry::Item {
            label: choice.label().into(),
            icon: None,
            shortcut: None,
            checked: choice == current,
            message: Some(Message::MenuAction(MenuAction::Appearance(choice))),
            info: None,
            destructive: false,
        })
        .collect()
}

/// The details panel's "Copy All" dropdown: one row per shape the metrics can be copied as, the
/// current one checked, matching the Theme and Font dropdowns.
fn metrics_format_entries(current: StatsFormat) -> Vec<ContextEntry> {
    StatsFormat::ALL
        .into_iter()
        .map(|format| ContextEntry::Item {
            label: format.label().into(),
            icon: Some(icons::CODE),
            shortcut: None,
            checked: format == current,
            message: Some(Message::CopyAllStats(format)),
            info: None,
            destructive: false,
        })
        .collect()
}

/// An entry that is disabled, with an explanation, when `reason` holds one — same shape as
/// `change_item`'s blocker, generalized for the git menu's state-dependent rows.
fn item_with_reason(
    label: &'static str,
    icon: &'static str,
    message: Message,
    reason: Option<&'static str>,
) -> ContextEntry {
    ContextEntry::Item {
        label: label.into(),
        icon: Some(icon),
        shortcut: None,
        checked: false,
        message: reason.is_none().then_some(message),
        info: reason.map(Into::into),
        destructive: false,
    }
}

/// The git footer's chevron menu (issue #77, TASK-014.09): three groups, separated by dividers —
/// Refresh Status/Copy Branch Name (always on); Fetch/Pull (rebase)/Push (disabled with a reason
/// when there's no upstream, or another one of the three is already running); View Changed
/// Files/Open in Terminal/Open in Git Client... (the last disabled when no client is configured).
/// Stage All/Unstage All/Commit... are implemented (`GitStageAll`/`GitUnstageAll`/
/// `ShowGitCommit`) but hidden from this menu — not ready to ship yet (TASK-037).
fn git_menu_entries(state: &State) -> Vec<ContextEntry> {
    let network_reason = match &state.git {
        None => Some("Not inside a Git repository"),
        Some(status) if status.upstream.is_none() => Some("No upstream configured"),
        Some(_) if state.git_op_in_flight.is_some() => Some("Another operation is running"),
        Some(_) => None,
    };
    let label_for = |idle: &'static str, op: crate::app::GitOp, running: &'static str| {
        if state.git_op_in_flight == Some(op) {
            running
        } else {
            idle
        }
    };
    let client_reason = state
        .config
        .git_client_choice()
        .is_none()
        .then_some("No Git client configured");
    vec![
        item(
            "Refresh Status",
            icons::REFRESH,
            None,
            Some(Message::RefreshGitStatus),
        ),
        item(
            "Copy Branch Name",
            icons::COPY,
            None,
            Some(Message::CopyGitBranchName),
        ),
        ContextEntry::Divider,
        item_with_reason(
            label_for("Fetch", crate::app::GitOp::Fetch, "Fetching…"),
            icons::ARROW_DOWN,
            Message::GitFetch,
            network_reason,
        ),
        item_with_reason(
            label_for("Pull (rebase)", crate::app::GitOp::PullRebase, "Pulling…"),
            icons::ARROW_DOWN,
            Message::GitPullRebase,
            network_reason,
        ),
        item_with_reason(
            label_for("Push", crate::app::GitOp::Push, "Pushing…"),
            icons::ARROW_UP,
            Message::GitPush,
            network_reason,
        ),
        ContextEntry::Divider,
        item(
            "View Changed Files",
            icons::FILE,
            None,
            Some(Message::ShowGitChangedFiles),
        ),
        item(
            "Open in Terminal",
            icons::CODE,
            None,
            Some(Message::OpenGitTerminal),
        ),
        item_with_reason(
            "Open in Git Client...",
            icons::EXTERNAL,
            Message::OpenGitClient,
            client_reason,
        ),
    ]
}

/// `loaded`'s bitmap, if it has one — a `Loaded::Svg` has no RGBA pixels to copy, so "Copy
/// Image" doesn't offer itself for one.
fn raster_handle(loaded: Option<Loaded>) -> Option<image::Handle> {
    match loaded {
        Some(Loaded::Raster(handle)) => Some(handle),
        _ => None,
    }
}

/// The menu for a right-clicked image: a local image keeps its file actions, a remote one gets
/// its URL instead; both get a reload action and the document-wide one beside it. "Copy Image"
/// appears only once the image has actually decoded to a bitmap.
fn image_entries(target: ImageTarget, loaded: Option<Loaded>) -> Vec<ContextEntry> {
    let handle = raster_handle(loaded);
    let copy_image = || {
        item(
            "Copy Image",
            icons::IMAGE,
            None,
            handle.clone().map(Message::CopyImage),
        )
    };
    let mut entries = match &target {
        ImageTarget::Local(path) => vec![
            item(
                "Open Image",
                icons::IMAGE,
                None,
                Some(Message::OpenImage(path.clone())),
            ),
            copy_image(),
            item(
                "Copy Image Path",
                icons::COPY,
                None,
                Some(Message::CopyImagePath(path.clone())),
            ),
        ],
        ImageTarget::Remote(url) => vec![
            copy_image(),
            item(
                "Copy Image URL",
                icons::COPY,
                None,
                Some(Message::CopyImageUrl(url.clone())),
            ),
        ],
    };
    entries.extend([
        ContextEntry::Divider,
        item(
            "Reload Image",
            icons::REFRESH,
            None,
            Some(Message::ReloadImage(target)),
        ),
        item(
            "Reload All Images",
            icons::REFRESH,
            None,
            Some(Message::ReloadAllImages),
        ),
        ContextEntry::Divider,
        item(
            "Copy Markdown Source",
            icons::CODE,
            None,
            Some(Message::CopySource),
        ),
    ]);
    entries
}

/// The menu for a right-clicked diagram: `Show Source`, `Copy Source` and `Copy Image` (once
/// it's actually rasterized) when it is drawn as a diagram, or just `Show Diagram` when a
/// right-click toggle already has it showing source.
fn diagram_entries(menu: DiagramMenu, handle: Option<image::Handle>) -> Vec<ContextEntry> {
    if menu.shown_as_source {
        vec![item(
            "Show Diagram",
            icons::CODE,
            None,
            Some(Message::ToggleDiagramSource(menu.source)),
        )]
    } else {
        vec![
            item(
                "Show Source",
                icons::CODE,
                None,
                Some(Message::ToggleDiagramSource(menu.source.clone())),
            ),
            item(
                "Copy Source",
                icons::COPY,
                None,
                Some(Message::CopyDiagramSource(menu.source)),
            ),
            item(
                "Copy Image",
                icons::IMAGE,
                None,
                handle.map(Message::CopyImage),
            ),
        ]
    }
}

/// The preview's menu. Selection items are disabled without a selection;
/// link items appear only when a link was right-clicked.
fn preview_entries(
    link: Option<markdown::Uri>,
    has_selection: bool,
    has_text: bool,
    document: Option<PathBuf>,
    load_remote_images: bool,
) -> Vec<ContextEntry> {
    let mut entries = vec![
        item(
            "Copy",
            icons::COPY,
            Some("Ctrl/⌘C"),
            has_selection.then_some(Message::CopySelection),
        ),
        item(
            "Select All",
            icons::SELECT_ALL,
            Some("Ctrl/⌘A"),
            has_text.then_some(Message::SelectAll),
        ),
        item(
            "Find Selection",
            icons::SEARCH,
            Some("Ctrl/⌘E"),
            has_selection.then_some(Message::FindSelection),
        ),
    ];
    if let Some(link) = link {
        entries.extend([
            ContextEntry::Divider,
            item(
                "Open Link",
                icons::EXTERNAL,
                None,
                Some(Message::LinkClicked(link.clone())),
            ),
            item(
                "Copy Link Address",
                icons::LINK,
                None,
                Some(Message::CopyLink(link)),
            ),
        ]);
    }
    entries.extend([
        ContextEntry::Divider,
        item(
            "Copy Markdown Source",
            icons::CODE,
            None,
            Some(Message::CopySource),
        ),
        item(
            "Copy Relative Path",
            icons::COPY,
            None,
            document.map(Message::CopyRelativePath),
        ),
        ContextEntry::Divider,
        load_remote_images_entry(load_remote_images),
    ]);
    entries
}

/// The "Autoload Remote Images" row at the foot of the preview menu (issue #30): checked while the
/// global setting is on. A static label, like `ToggleMinimap`'s "Show Minimap", so it never
/// overflows the menu's width the way a state-flipping sentence can.
fn load_remote_images_entry(enabled: bool) -> ContextEntry {
    ContextEntry::Item {
        label: "Autoload Remote Images".into(),
        icon: None,
        shortcut: None,
        checked: enabled,
        message: Some(Message::ToggleLoadRemoteImages),
        info: None,
        destructive: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edit_document_hint_is_the_bound_key() {
        let state = DocumentActionState {
            editing: false,
            dirty: false,
            can_undo: false,
            can_redo: false,
        };
        let hint = document_entries(state, PathBuf::from("a.md"))
            .into_iter()
            .find_map(|entry| match entry {
                ContextEntry::Item {
                    label, shortcut, ..
                } if label == "Edit Document" => shortcut,
                _ => None,
            });
        let bound =
            crate::domain::keymap::label_for(crate::domain::keymap::Command::StartEdit, false);
        assert_eq!(hint.map(str::to_string), bound);
    }

    #[test]
    fn nav_menus_offer_the_issue_38_actions() {
        let dir = || PathBuf::from("/a/docs");
        assert_eq!(
            labels(&new_entries(dir())),
            vec![("New Markdown File", true), ("New Folder", true)]
        );
        let folder_menu = folder_entries(dir(), None);
        let folder = labels(&folder_menu);
        assert_eq!(folder.len(), 9);
        assert_eq!(folder[0].0, "New Markdown File");
        assert_eq!(folder[4], ("Copy Path", true));
        assert_eq!(folder[5], ("Copy Relative Path", true));
        assert_eq!(folder[7], ("Rename…", true));
        assert_eq!(folder[8], ("Move to Trash", true));
        let file_menu = file_entries(PathBuf::from("/a/docs/x.md"));
        let file = labels(&file_menu);
        assert_eq!(
            file.iter().map(|(label, _)| *label).collect::<Vec<_>>(),
            [
                reveal_label(),
                "—",
                "Open in New Window",
                "Open with Default App",
                "—",
                "Rename…",
                "Copy Path",
                "Copy Relative Path",
                "—",
                "Move to Trash"
            ]
        );
    }

    #[test]
    fn only_move_to_trash_is_marked_destructive() {
        let is_destructive = |entry: &ContextEntry| matches!(entry, ContextEntry::Item { destructive, .. } if *destructive);
        let folder = folder_entries(PathBuf::from("/a/docs"), None);
        assert!(!is_destructive(&folder[7])); // Rename…
        assert!(is_destructive(&folder[8])); // Move to Trash
        let file = file_entries(PathBuf::from("/a/docs/x.md"));
        assert!(!is_destructive(&file[5])); // Rename…
        assert!(is_destructive(&file[9])); // Move to Trash
    }

    #[test]
    fn a_folder_with_other_files_gets_disabled_rename_and_trash_with_an_explanation() {
        let menu = folder_entries(PathBuf::from("/a/docs"), Some("because".into()));
        let labelled = labels(&menu);
        assert_eq!(labelled[7], ("Rename…", false));
        assert_eq!(labelled[8], ("Move to Trash", false));
        for entry in &menu[7..] {
            assert!(matches!(
                entry,
                ContextEntry::Item { info: Some(text), .. } if text == "because"
            ));
        }
        // Creating and revealing stay available.
        assert_eq!(labelled[0], ("New Markdown File", true));
        assert!(labelled[3].1);
    }

    #[test]
    fn right_clicking_nav_blank_space_needs_an_open_folder() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::NavBlank,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context.is_none());
    }

    #[test]
    fn font_dropdown_lists_every_font_and_checks_only_the_current_one() {
        let entries = font_entries(FontChoice::Serif);
        assert_eq!(entries.len(), FontChoice::ALL.len());
        let checked: Vec<_> = entries
            .iter()
            .filter_map(|entry| match entry {
                ContextEntry::Item { label, checked, .. } if *checked => Some(label.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(checked, ["Serif · Source Serif 4"]);
    }

    #[test]
    fn document_actions_enable_each_edit_command_only_when_it_can_act() {
        let path = || PathBuf::from("/a/x.md");
        let idle = DocumentActionState {
            editing: false,
            dirty: false,
            can_undo: false,
            can_redo: false,
        };
        assert_eq!(
            labels(&document_entries(idle, path())),
            vec![
                ("Edit Document", true),
                ("Save", false),
                ("Undo", false),
                ("Redo", false),
                ("—", false),
                ("Copy Path", true),
                ("Copy Relative Path", true),
                ("Copy Markdown Source", true),
            ]
        );
        let busy = DocumentActionState {
            editing: true,
            dirty: true,
            can_undo: true,
            can_redo: false,
        };
        let menu = document_entries(busy, path());
        let rows = labels(&menu);
        assert_eq!(
            rows[..4],
            [
                ("Stop Editing", true),
                ("Save", true),
                ("Undo", true),
                ("Redo", false),
            ]
        );
    }

    #[test]
    fn layout_dropdown_offers_tree_and_list_with_the_current_one_checked() {
        for current in [NavLayout::Tree, NavLayout::List] {
            let entries = layout_entries(current);
            let rows: Vec<_> = entries
                .iter()
                .map(|entry| match entry {
                    ContextEntry::Item { label, checked, .. } => (label.as_ref(), *checked),
                    ContextEntry::Divider => ("—", false),
                })
                .collect();
            assert_eq!(
                rows,
                [
                    ("View as Tree", current == NavLayout::Tree),
                    ("View as List", current == NavLayout::List)
                ]
            );
        }
    }

    #[test]
    fn the_files_tab_dropdown_also_offers_excluded_files_and_folders() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenNavLayoutDropdown(iced::Rectangle::default()));
        let menu = state.menus.context.take().expect("menu opens");
        assert!(matches!(
            menu.entries.last(),
            Some(ContextEntry::Item {
                label,
                icon: Some(_),
                message: Some(Message::OpenExcludeDialog),
                ..
            }) if label.as_ref() == "Excluded Files and Folders…"
        ));
    }

    #[test]
    fn theme_dropdown_lists_every_theme_and_checks_only_the_current_one() {
        let entries = theme_entries(AppearanceChoice::Dark);
        assert_eq!(entries.len(), AppearanceChoice::ALL.len());
        let checked: Vec<_> = entries
            .iter()
            .filter_map(|entry| match entry {
                ContextEntry::Item { label, checked, .. } if *checked => Some(label.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(checked, ["Dark"]);
    }

    #[test]
    fn metrics_format_menu_lists_every_shape_and_checks_only_the_current_one() {
        let entries = metrics_format_entries(StatsFormat::Yaml);
        assert_eq!(entries.len(), StatsFormat::ALL.len());
        let checked: Vec<_> = entries
            .iter()
            .filter_map(|entry| match entry {
                ContextEntry::Item { label, checked, .. } if *checked => Some(label.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(checked, ["YAML"]);
        assert!(matches!(
            &entries[0],
            ContextEntry::Item {
                message: Some(Message::CopyAllStats(StatsFormat::PlainText)),
                ..
            }
        ));
    }

    fn labels(entries: &[ContextEntry]) -> Vec<(&str, bool)> {
        entries
            .iter()
            .map(|entry| match entry {
                ContextEntry::Item { label, message, .. } => (label.as_ref(), message.is_some()),
                ContextEntry::Divider => ("—", false),
            })
            .collect()
    }

    #[test]
    fn plugin_status_menu_lists_every_status_and_checks_the_current_one() {
        let entries = plugin_status_entries(3, crate::plugin::StatusKind::Obsolete);
        assert_eq!(
            labels(&entries),
            vec![
                ("Open", true),
                ("Ongoing", true),
                ("Checked", true),
                ("Obsolete", true),
                ("In question", true),
            ]
        );
        let checked: Vec<bool> = entries
            .iter()
            .map(|e| matches!(e, ContextEntry::Item { checked: true, .. }))
            .collect();
        assert_eq!(checked, vec![false, false, false, true, false]);
    }

    fn test_handle() -> image::Handle {
        image::Handle::from_rgba(1, 1, vec![0, 0, 0, 255])
    }

    #[test]
    fn image_menu_opens_and_copies_the_path() {
        let entries = image_entries(ImageTarget::Local(PathBuf::from("/tmp/a.png")), None);
        assert_eq!(
            labels(&entries),
            vec![
                ("Open Image", true),
                ("Copy Image", false),
                ("Copy Image Path", true),
                ("—", false),
                ("Reload Image", true),
                ("Reload All Images", true),
                ("—", false),
                ("Copy Markdown Source", true),
            ]
        );
    }

    #[test]
    fn image_menu_offers_copy_image_once_it_has_decoded() {
        let entries = image_entries(
            ImageTarget::Local(PathBuf::from("/tmp/a.png")),
            Some(Loaded::Raster(test_handle())),
        );
        assert!(matches!(
            &entries[1],
            ContextEntry::Item {
                label,
                message: Some(Message::CopyImage(_)),
                ..
            } if label.as_ref() == "Copy Image"
        ));
    }

    #[test]
    fn remote_image_menu_copies_the_url_instead_of_opening() {
        let entries = image_entries(ImageTarget::Remote("https://x.test/a.png".into()), None);
        assert_eq!(
            labels(&entries),
            vec![
                ("Copy Image", false),
                ("Copy Image URL", true),
                ("—", false),
                ("Reload Image", true),
                ("Reload All Images", true),
                ("—", false),
                ("Copy Markdown Source", true),
            ]
        );
    }

    #[test]
    fn a_drawn_diagrams_menu_offers_to_show_and_copy_its_source() {
        let entries = diagram_entries(
            DiagramMenu {
                source: "flowchart LR\nA --> B".to_string(),
                shown_as_source: false,
            },
            None,
        );
        assert_eq!(
            labels(&entries),
            vec![
                ("Show Source", true),
                ("Copy Source", true),
                ("Copy Image", false),
            ]
        );
    }

    #[test]
    fn a_rendered_diagrams_menu_offers_to_copy_its_image() {
        let entries = diagram_entries(
            DiagramMenu {
                source: "flowchart LR\nA --> B".to_string(),
                shown_as_source: false,
            },
            Some(test_handle()),
        );
        assert!(matches!(
            &entries[2],
            ContextEntry::Item {
                label,
                message: Some(Message::CopyImage(_)),
                ..
            } if label.as_ref() == "Copy Image"
        ));
    }

    #[test]
    fn a_diagram_shown_as_source_offers_to_show_the_diagram_instead() {
        let entries = diagram_entries(
            DiagramMenu {
                source: "flowchart LR\nA --> B".to_string(),
                shown_as_source: true,
            },
            Some(test_handle()),
        );
        assert_eq!(labels(&entries), vec![("Show Diagram", true)]);
    }

    #[test]
    fn preview_menu_disables_selection_items_without_a_selection() {
        assert_eq!(
            labels(&preview_entries(
                None,
                false,
                true,
                Some(PathBuf::from("/a/x.md")),
                false
            )),
            vec![
                ("Copy", false),
                ("Select All", true),
                ("Find Selection", false),
                ("—", false),
                ("Copy Markdown Source", true),
                ("Copy Relative Path", true),
                ("—", false),
                ("Autoload Remote Images", true),
            ]
        );
    }

    #[test]
    fn preview_menu_adds_link_items_for_a_link() {
        let entries = preview_entries(Some("https://example.com".into()), true, true, None, false);
        assert_eq!(
            labels(&entries)[..6],
            [
                ("Copy", true),
                ("Select All", true),
                ("Find Selection", true),
                ("—", false),
                ("Open Link", true),
                ("Copy Link Address", true),
            ]
        );
    }

    #[test]
    fn picking_an_entry_closes_the_menu_and_runs_it() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context.is_some());
        let _ = state.update(Message::ContextMenuPick(0));
        assert!(state.menus.context.is_none());
    }

    #[test]
    fn pressing_the_menu_panel_keeps_it_open() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::ContextMenuInert);
        assert!(state.menus.context.is_some());
    }

    #[test]
    fn a_right_clicked_image_opens_the_image_menu_once() {
        let mut state = State::blank();
        let _ = state.update(Message::ContextImagePressed(ImageTarget::Local(
            PathBuf::from("/tmp/a.png"),
        )));
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context_image.is_none());
        let menu = state.menus.context.as_ref().unwrap();
        assert_eq!(labels(&menu.entries)[0], ("Open Image", true));
    }

    #[test]
    fn a_right_clicked_diagram_opens_the_diagram_menu_once_and_wins_over_no_image() {
        let mut state = State::blank();
        let _ = state.update(Message::ContextDiagramPressed(DiagramMenu {
            source: "flowchart LR\nA --> B".to_string(),
            shown_as_source: false,
        }));
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context_diagram.is_none());
        let menu = state.menus.context.as_ref().unwrap();
        assert_eq!(labels(&menu.entries)[0], ("Show Source", true));
    }

    #[test]
    fn a_right_clicked_link_is_used_once() {
        let mut state = State::blank();
        let _ = state.update(Message::ContextLinkPressed("https://example.com".into()));
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context_link.is_none());
        let menu = state.menus.context.as_ref().unwrap();
        assert!(menu.entries.iter().any(|entry| matches!(
            entry,
            ContextEntry::Item { label, .. } if label == "Open Link"
        )));
    }

    #[test]
    fn every_nav_menu_ends_with_a_show_or_hide_text_files_row() {
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: PathBuf::from("/a"),
            files: vec![],
            query: String::new(),
            selected: None,
        };
        let targets = || {
            [
                ContextTarget::NavBlank,
                ContextTarget::NavFolder(PathBuf::from("/a/docs")),
                ContextTarget::NavFile(PathBuf::from("/a/x.md")),
            ]
        };
        for (shown, target) in [false, true]
            .into_iter()
            .flat_map(|shown| targets().map(move |target| (shown, target)))
        {
            state.config.files.show_text = shown;
            state.config.files.show_images = shown;
            let _ = state.update(Message::OpenContextMenu(target, iced::Point::ORIGIN));
            let menu = state.menus.context.take().expect("menu opens");
            assert!(matches!(
                menu.entries.last(),
                Some(ContextEntry::Item { label, icon: None, checked, message: Some(Message::ToggleShowImages), .. })
                    if label.as_ref() == "Include Images" && *checked == shown
            ));
            assert!(matches!(
                &menu.entries[menu.entries.len() - 2],
                ContextEntry::Item { label, icon: None, checked, message: Some(Message::ToggleShowTextFiles), .. }
                    if label.as_ref() == "Include Text Files (.txt)" && *checked == shown
            ));
            assert!(matches!(
                menu.entries[menu.entries.len() - 3],
                ContextEntry::Divider
            ));
            // Above it, a divider and the checked tree/list pair.
            let n = menu.entries.len();
            assert!(
                matches!(menu.entries[n - 5], ContextEntry::Item { ref label, checked: true, .. } if label.as_ref() == "View as Tree")
            );
            assert!(
                matches!(menu.entries[n - 4], ContextEntry::Item { ref label, checked: false, .. } if label.as_ref() == "View as List")
            );
        }
        // The New dropdown does not carry it, and neither does the preview's menu.
        assert_eq!(new_entries(PathBuf::from("/a")).len(), 2);
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        let menu = state.menus.context.take().expect("menu opens");
        assert!(!menu.entries.iter().any(|entry| matches!(
            entry,
            ContextEntry::Item {
                message: Some(Message::ToggleShowTextFiles) | Some(Message::ToggleShowImages),
                ..
            }
        )));
    }

    fn folder_state_with_git(status: crate::domain::git::GitWorkspaceStatus) -> State {
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: status.repo_root.clone(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.git = Some(status);
        state
    }

    fn git_status_with_upstream(
        staged: usize,
        unstaged: usize,
    ) -> crate::domain::git::GitWorkspaceStatus {
        use crate::domain::git::{GitHead, GitWorkspaceStatus};
        GitWorkspaceStatus {
            repo_root: PathBuf::from("/repo"),
            workspace_path: PathBuf::from("/repo"),
            workspace_prefix: String::new(),
            branch: GitHead::Branch("main".into()),
            upstream: Some("origin/main".into()),
            ahead: None,
            behind: None,
            staged,
            unstaged,
            untracked: 0,
            conflicted: 0,
            changed_files: Vec::new(),
        }
    }

    #[test]
    fn git_menu_offers_the_v2_sectioned_actions_in_order() {
        let state = folder_state_with_git(git_status_with_upstream(1, 0));
        let entries = git_menu_entries(&state);
        assert_eq!(
            labels(&entries),
            vec![
                ("Refresh Status", true),
                ("Copy Branch Name", true),
                ("—", false),
                ("Fetch", true),
                ("Pull (rebase)", true),
                ("Push", true),
                ("—", false),
                ("View Changed Files", true),
                ("Open in Terminal", true),
                ("Open in Git Client...", false),
            ]
        );
    }

    #[test]
    fn fetch_pull_push_are_disabled_without_an_upstream() {
        use crate::domain::git::{GitHead, GitWorkspaceStatus};
        let state = folder_state_with_git(GitWorkspaceStatus {
            repo_root: PathBuf::from("/repo"),
            workspace_path: PathBuf::from("/repo"),
            workspace_prefix: String::new(),
            branch: GitHead::Branch("main".into()),
            upstream: None,
            ahead: None,
            behind: None,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicted: 0,
            changed_files: Vec::new(),
        });
        let entries = git_menu_entries(&state);
        let labels = labels(&entries);
        assert_eq!(labels[3], ("Fetch", false));
        assert_eq!(labels[4], ("Pull (rebase)", false));
        assert_eq!(labels[5], ("Push", false));
    }

    #[test]
    fn fetch_pull_push_are_disabled_and_relabeled_while_one_is_in_flight() {
        let mut state = folder_state_with_git(git_status_with_upstream(0, 0));
        state.git_op_in_flight = Some(crate::app::GitOp::Push);
        let entries = git_menu_entries(&state);
        let labels = labels(&entries);
        assert_eq!(labels[3], ("Fetch", false));
        assert_eq!(labels[4], ("Pull (rebase)", false));
        assert_eq!(labels[5], ("Pushing…", false));
    }

    #[test]
    fn open_in_git_client_is_enabled_once_a_client_is_configured() {
        let mut state = folder_state_with_git(git_status_with_upstream(0, 0));
        state.config.git.client = Some("gitkraken".to_string());
        let entries = git_menu_entries(&state);
        assert_eq!(labels(&entries)[9], ("Open in Git Client...", true));
    }

    #[test]
    fn the_git_footers_chevron_opens_its_menu() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenGitMenu(iced::Rectangle::default()));
        let menu = state.menus.context.take().expect("menu opens");
        assert_eq!(labels(&menu.entries)[0], ("Refresh Status", true));
    }
}
