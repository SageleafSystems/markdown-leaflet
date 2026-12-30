// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS menu bar adapter. All actions still flow through `State::update`.

use crate::actions::MenuAction;
use crate::config::{AppearanceChoice, FontChoice};
use crate::domain::editors::{EDITORS, EditorOption};
use crate::domain::keymap::{self, Command, KeyName};
use crate::domain::recent::RecentItem;
use muda::accelerator::{Accelerator, CMD_OR_CTRL, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use std::cell::{Cell, RefCell};

struct NativeMenu {
    _menu: Menu,
    recent: Submenu,
    recent_items: Vec<MenuItem>,
    path_item: MenuItem,
}

thread_local! {
    static MENU: RefCell<Option<NativeMenu>> = const { RefCell::new(None) };
    static ATTEMPTED: Cell<bool> = const { Cell::new(false) };
}

const DEFAULT_EDITOR_BUILTIN: &str = "default_editor:builtin";
const DEFAULT_EDITOR_PREFIX: &str = "default_editor:";

/// Maps a "Double-Click Opens" menu id to its choice: `Some(None)` is the
/// built-in editor, `Some(Some(_))` an external one, `None` not our id.
fn default_editor_choice(id: &str) -> Option<Option<EditorOption>> {
    if id == DEFAULT_EDITOR_BUILTIN {
        return Some(None);
    }
    let index = id
        .strip_prefix(DEFAULT_EDITOR_PREFIX)?
        .parse::<usize>()
        .ok()?;
    Some(Some(EDITORS.get(index)?.clone()))
}

fn item(id: &'static str, label: &'static str) -> MenuItem {
    MenuItem::with_id(id, label, true, None)
}

/// A menu item with its accelerator taken from `command`'s keymap chord,
/// when it has one that a menu accelerator can express (a single printable
/// key, as today's commands all use).
fn item_for(id: &'static str, label: &'static str, command: Command) -> MenuItem {
    MenuItem::with_id(id, label, true, accelerator_for(command))
}

fn accelerator_for(command: Command) -> Option<Accelerator> {
    let chord = keymap::chord_for(command)?;
    let KeyName::Char(c) = chord.key else {
        return None;
    };
    let code = match c {
        'a'..='z' => {
            const LETTERS: [Code; 26] = [
                Code::KeyA,
                Code::KeyB,
                Code::KeyC,
                Code::KeyD,
                Code::KeyE,
                Code::KeyF,
                Code::KeyG,
                Code::KeyH,
                Code::KeyI,
                Code::KeyJ,
                Code::KeyK,
                Code::KeyL,
                Code::KeyM,
                Code::KeyN,
                Code::KeyO,
                Code::KeyP,
                Code::KeyQ,
                Code::KeyR,
                Code::KeyS,
                Code::KeyT,
                Code::KeyU,
                Code::KeyV,
                Code::KeyW,
                Code::KeyX,
                Code::KeyY,
                Code::KeyZ,
            ];
            LETTERS[(c as u8 - b'a') as usize]
        }
        '0'..='9' => {
            const DIGITS: [Code; 10] = [
                Code::Digit0,
                Code::Digit1,
                Code::Digit2,
                Code::Digit3,
                Code::Digit4,
                Code::Digit5,
                Code::Digit6,
                Code::Digit7,
                Code::Digit8,
                Code::Digit9,
            ];
            DIGITS[(c as u8 - b'0') as usize]
        }
        '/' => Code::Slash,
        '=' | '+' => Code::Equal,
        '-' => Code::Minus,
        _ => return None,
    };
    let mut mods = Modifiers::empty();
    if chord.primary {
        mods |= CMD_OR_CTRL;
    }
    if chord.shift {
        mods |= Modifiers::SHIFT;
    }
    if chord.alt {
        mods |= Modifiers::ALT;
    }
    Some(Accelerator::new(mods, code))
}

/// Installs the menu bar once. Call it after the event loop has launched:
/// winit replaces the main menu with its own default when launching, so a
/// menu installed during startup is lost.
pub fn install(recents: &[RecentItem]) {
    if ATTEMPTED.with(|attempted| attempted.replace(true)) {
        return;
    }
    let result = (|| -> muda::Result<NativeMenu> {
        let menu = Menu::new();
        let app = Submenu::new("Markdown Leaflet", true);
        app.append(&item("about", "About Markdown Leaflet"))?;
        app.append(&PredefinedMenuItem::separator())?;
        app.append(&item_for("quit", "Quit Markdown Leaflet", Command::Quit))?;
        menu.append(&app)?;

        let file = Submenu::new("File", true);
        file.append(&item_for("open_file", "Open File…", Command::OpenFile))?;
        file.append(&item_for(
            "open_folder",
            "Open Folder…",
            Command::OpenFolder,
        ))?;
        file.append(&item_for(
            "open_folder_in_new_tab",
            "Open Folder in New Tab…",
            Command::OpenFolderInNewTab,
        ))?;
        let recent = Submenu::new("Open Recent", true);
        file.append(&recent)?;
        file.append(&PredefinedMenuItem::separator())?;
        file.append(&item_for(
            "close_current",
            "Close Current",
            Command::CloseCurrent,
        ))?;
        file.append(&PredefinedMenuItem::separator())?;
        file.append(&item_for("print", "Print…", Command::Print))?;
        file.append(&PredefinedMenuItem::separator())?;
        file.append(&item("clear_image_cache", "Clear Image Cache"))?;
        menu.append(&file)?;

        let view = Submenu::new("View", true);
        view.append(&item_for("show_files", "Show Files", Command::ToggleFiles))?;
        view.append(&item_for(
            "show_outline",
            "Show Outline",
            Command::ShowOutline,
        ))?;
        view.append(&item_for(
            "show_details",
            "Show Details",
            Command::ShowDetails,
        ))?;
        view.append(&item_for(
            "toggle_minimap",
            "Show Minimap",
            Command::ToggleMinimap,
        ))?;
        view.append(&item_for(
            "toggle_frontmatter",
            "Show Frontmatter",
            Command::ToggleFrontmatter,
        ))?;
        view.append(&item("toggle_line_numbers", "Show Line Numbers"))?;
        view.append(&item_for(
            "view_source",
            "View Source",
            Command::ToggleSourceView,
        ))?;
        view.append(&PredefinedMenuItem::separator())?;
        view.append(&item_for("zoom_in", "Zoom In", Command::ZoomIn))?;
        view.append(&item_for("zoom_out", "Zoom Out", Command::ZoomOut))?;
        view.append(&item_for("zoom_reset", "Reset Zoom", Command::ZoomReset))?;
        view.append(&PredefinedMenuItem::separator())?;
        let appearance = Submenu::new("Appearance", true);
        appearance.append(&item("appearance_system", "System"))?;
        appearance.append(&item("appearance_light", "Light"))?;
        appearance.append(&item("appearance_dark", "Dark"))?;
        view.append(&appearance)?;
        let font = Submenu::new("Preview Font", true);
        font.append(&item("font_system", "System"))?;
        font.append(&item("font_sans", "Sans"))?;
        font.append(&item("font_serif", "Serif"))?;
        font.append(&item("font_mono", "Mono"))?;
        view.append(&font)?;
        view.append(&item_for(
            "reload_theme",
            "Reload Theme",
            Command::ReloadTheme,
        ))?;
        view.append(&PredefinedMenuItem::separator())?;
        view.append(&item("ask_external_links", "Ask About External Links"))?;
        let editor = Submenu::new("Double-Click Opens", true);
        editor.append(&MenuItem::with_id(
            DEFAULT_EDITOR_BUILTIN,
            "Built-in Editor",
            true,
            None,
        ))?;
        for (index, option) in EDITORS.iter().enumerate() {
            editor.append(&MenuItem::with_id(
                format!("{DEFAULT_EDITOR_PREFIX}{index}"),
                option.name,
                true,
                None,
            ))?;
        }
        view.append(&editor)?;
        menu.append(&view)?;

        let help = Submenu::new("Help", true);
        help.append(&item_for(
            "shortcuts",
            "Keyboard Shortcuts",
            Command::ShowShortcuts,
        ))?;
        help.append(&PredefinedMenuItem::separator())?;
        let path_item = item("toggle_path", path_label(crate::command::cli_installed()));
        help.append(&path_item)?;
        menu.append(&help)?;
        menu.init_for_nsapp();
        Ok(NativeMenu {
            _menu: menu,
            recent,
            recent_items: Vec::new(),
            path_item,
        })
    })();
    match result {
        Ok(native) => {
            MENU.with(|slot| *slot.borrow_mut() = Some(native));
            refresh(recents);
        }
        Err(error) => eprintln!("Could not install macOS menu: {error}"),
    }
}

fn path_label(installed: bool) -> &'static str {
    if installed {
        "Remove from PATH"
    } else {
        "Add to PATH"
    }
}

/// Relabels the Help menu's PATH item after it is toggled.
pub fn set_path_installed(installed: bool) {
    MENU.with(|slot| {
        if let Some(native) = slot.borrow().as_ref() {
            native.path_item.set_text(path_label(installed));
        }
    });
}

pub fn refresh(recents: &[RecentItem]) {
    MENU.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(native) = slot.as_mut() else { return };
        for item in native.recent_items.drain(..) {
            if let Err(error) = native.recent.remove(&item) {
                eprintln!("Could not update Recent menu: {error}");
            }
        }
        for (index, recent) in recents.iter().enumerate() {
            let item = MenuItem::with_id(format!("recent:{index}"), recent.label(), true, None);
            match native.recent.append(&item) {
                Ok(()) => native.recent_items.push(item),
                Err(error) => eprintln!("Could not update Recent menu: {error}"),
            }
        }
    });
}

pub fn next_action(recents: &[RecentItem]) -> Option<MenuAction> {
    let event = MenuEvent::receiver().try_recv().ok()?;
    let id = event.id.as_ref();
    let action = match id {
        "about" => MenuAction::About,
        "quit" => MenuAction::Quit,
        "open_file" => MenuAction::OpenFile,
        "open_folder" => MenuAction::OpenFolder,
        "open_folder_in_new_tab" => MenuAction::OpenFolderInNewTab,
        "close_current" => MenuAction::CloseCurrent,
        "print" => MenuAction::Print,
        "clear_image_cache" => MenuAction::ClearImageCache,
        "show_files" => MenuAction::ShowFiles,
        "show_outline" => MenuAction::ShowOutline,
        "show_details" => MenuAction::ShowDetails,
        "toggle_minimap" => MenuAction::ToggleMinimap,
        "toggle_frontmatter" => MenuAction::ToggleFrontmatter,
        "toggle_line_numbers" => MenuAction::ToggleLineNumbers,
        "view_source" => MenuAction::ToggleSourceView,
        "appearance_system" => MenuAction::Appearance(AppearanceChoice::System),
        "appearance_light" => MenuAction::Appearance(AppearanceChoice::Light),
        "appearance_dark" => MenuAction::Appearance(AppearanceChoice::Dark),
        "font_system" => MenuAction::PreviewFont(FontChoice::System),
        "font_sans" => MenuAction::PreviewFont(FontChoice::Sans),
        "font_serif" => MenuAction::PreviewFont(FontChoice::Serif),
        "font_mono" => MenuAction::PreviewFont(FontChoice::Mono),
        "zoom_in" => MenuAction::ZoomIn,
        "zoom_out" => MenuAction::ZoomOut,
        "zoom_reset" => MenuAction::ResetZoom,
        "reload_theme" => MenuAction::ReloadTheme,
        "ask_external_links" => MenuAction::AskAboutExternalLinks,
        "shortcuts" => MenuAction::Shortcuts,
        "toggle_path" => MenuAction::TogglePathInstall,
        _ => {
            if let Some(choice) = default_editor_choice(id) {
                MenuAction::SetDefaultEditor(choice)
            } else {
                let index = id.strip_prefix("recent:")?.parse::<usize>().ok()?;
                MenuAction::Recent(recents.get(index)?.clone())
            }
        }
    };
    Some(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_editor_ids_map_to_choices() {
        assert_eq!(default_editor_choice("default_editor:builtin"), Some(None));
        assert_eq!(
            default_editor_choice("default_editor:1"),
            Some(Some(EDITORS[1].clone()))
        );
        assert_eq!(default_editor_choice("default_editor:99"), None);
        assert_eq!(default_editor_choice("recent:1"), None);
    }
}
