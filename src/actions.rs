// SPDX-License-Identifier: GPL-3.0-or-later
//! User-triggered menu commands shared by the in-window and native menus.

use crate::config::AppearanceChoice;
use crate::domain::recent::RecentItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    About,
    Quit,
    OpenFile,
    OpenFolder,
    Recent(RecentItem),
    CloseCurrent,
    ShowFiles,
    ShowOutline,
    ShowDetails,
    Appearance(AppearanceChoice),
    ReloadTheme,
    Shortcuts,
}

impl std::fmt::Display for MenuAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::About => "About Markdown Preview",
            Self::Quit => "Quit",
            Self::OpenFile => "Open File…",
            Self::OpenFolder => "Open Folder…",
            Self::Recent(item) => return f.write_str(&item.compact_label()),
            Self::CloseCurrent => "Close Current",
            Self::ShowFiles => "Show Files",
            Self::ShowOutline => "Show Outline",
            Self::ShowDetails => "Show Details",
            Self::Appearance(AppearanceChoice::System) => "Appearance: System",
            Self::Appearance(AppearanceChoice::Light) => "Appearance: Light",
            Self::Appearance(AppearanceChoice::Dark) => "Appearance: Dark",
            Self::Appearance(AppearanceChoice::Nord) => "Appearance: Nord",
            Self::Appearance(AppearanceChoice::Solarized) => "Appearance: Solarized",
            Self::ReloadTheme => "Reload Theme",
            Self::Shortcuts => "Keyboard Shortcuts",
        };
        f.write_str(label)
    }
}
