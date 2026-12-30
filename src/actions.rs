// SPDX-License-Identifier: GPL-3.0-or-later
//! User-triggered menu commands shared by the in-window and native menus.

use crate::config::{AppearanceChoice, FontChoice};
use crate::domain::editors::EditorOption;
use crate::domain::recent::RecentItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    About,
    Quit,
    OpenFile,
    OpenFolder,
    /// Opens a folder picker whose result becomes a new tab (STORY-018.05), the File menu's own
    /// way to reach what the tab strip's add button does directly.
    OpenFolderInNewTab,
    Recent(RecentItem),
    CloseCurrent,
    /// Export the current document to PDF and hand it to the OS (TASK-023).
    Print,
    /// Deletes the on-disk cache of fetched remote images and refetches whatever's showing
    /// (issue #30 follow-up).
    ClearImageCache,
    /// Adds or removes the command-line link, whichever `State::cli_installed` says is next
    /// (issues #89, #104).
    TogglePathInstall,
    ShowFiles,
    ShowOutline,
    ShowDetails,
    ToggleMinimap,
    ToggleFrontmatter,
    ToggleLineNumbers,
    ToggleSourceView,
    /// Toggles the preview pane's read-only Diff view (STORY-078), toolbar-only in v1 -- no
    /// keyboard shortcut or native-menu entry.
    ToggleDiffView,
    Appearance(AppearanceChoice),
    PreviewFont(FontChoice),
    ReloadTheme,
    /// Show the external-link dialog again instead of applying a remembered choice.
    AskAboutExternalLinks,
    Shortcuts,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    /// What double-clicking a file opens it with (issue #84): the built-in editor (`None`) or a
    /// named external one.
    SetDefaultEditor(Option<EditorOption>),
}

impl std::fmt::Display for MenuAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::About => "About Markdown Leaflet",
            Self::Quit => "Quit",
            Self::OpenFile => "Open File…",
            Self::OpenFolder => "Open Folder…",
            Self::OpenFolderInNewTab => "Open Folder in New Tab…",
            Self::Recent(item) => return f.write_str(&item.compact_label()),
            Self::CloseCurrent => "Close Current",
            Self::Print => "Print…",
            Self::ClearImageCache => "Clear Image Cache",
            Self::TogglePathInstall => "Add to PATH",
            Self::ShowFiles => "Show Files",
            Self::ShowOutline => "Show Outline",
            Self::ShowDetails => "Show Details",
            Self::ToggleMinimap => "Show Minimap",
            Self::ToggleFrontmatter => "Show Frontmatter",
            Self::ToggleLineNumbers => "Show Line Numbers",
            Self::ToggleSourceView => "View Source",
            Self::ToggleDiffView => "View Diff",
            Self::Appearance(AppearanceChoice::System) => "Appearance: System",
            Self::Appearance(AppearanceChoice::Light) => "Appearance: Light",
            Self::Appearance(AppearanceChoice::Dark) => "Appearance: Dark",
            Self::PreviewFont(FontChoice::System) => "Preview Font: System",
            Self::PreviewFont(FontChoice::Sans) => "Preview Font: Sans",
            Self::PreviewFont(FontChoice::Serif) => "Preview Font: Serif",
            Self::PreviewFont(FontChoice::Mono) => "Preview Font: Mono",
            Self::ReloadTheme => "Reload Theme",
            Self::AskAboutExternalLinks => "Ask About External Links",
            Self::Shortcuts => "Keyboard Shortcuts",
            Self::ZoomIn => "Zoom In",
            Self::ZoomOut => "Zoom Out",
            Self::ResetZoom => "Reset Zoom",
            Self::SetDefaultEditor(None) => "Double-Click Opens: Built-in Editor",
            Self::SetDefaultEditor(Some(editor)) => {
                return write!(f, "Double-Click Opens: {}", editor.name);
            }
        };
        f.write_str(label)
    }
}
