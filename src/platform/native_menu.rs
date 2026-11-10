// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS menu bar adapter. All actions still flow through `State::update`.

use crate::actions::MenuAction;
use crate::config::AppearanceChoice;
use crate::domain::recent::RecentItem;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use std::cell::{Cell, RefCell};

struct NativeMenu {
    _menu: Menu,
    recent: Submenu,
    recent_items: Vec<MenuItem>,
}

thread_local! {
    static MENU: RefCell<Option<NativeMenu>> = const { RefCell::new(None) };
    static ATTEMPTED: Cell<bool> = const { Cell::new(false) };
}

fn item(id: &'static str, label: &'static str) -> MenuItem {
    MenuItem::with_id(id, label, true, None)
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
        let app = Submenu::new("Markdown Preview", true);
        app.append(&item("about", "About Markdown Preview"))?;
        app.append(&PredefinedMenuItem::separator())?;
        app.append(&item("quit", "Quit Markdown Preview"))?;
        menu.append(&app)?;

        let file = Submenu::new("File", true);
        file.append(&item("open_file", "Open File…"))?;
        file.append(&item("open_folder", "Open Folder…"))?;
        let recent = Submenu::new("Open Recent", true);
        file.append(&recent)?;
        file.append(&PredefinedMenuItem::separator())?;
        file.append(&item("close_current", "Close Current"))?;
        menu.append(&file)?;

        let view = Submenu::new("View", true);
        view.append(&item("show_files", "Show Files"))?;
        view.append(&item("show_outline", "Show Outline"))?;
        view.append(&item("show_details", "Show Details"))?;
        view.append(&PredefinedMenuItem::separator())?;
        let appearance = Submenu::new("Appearance", true);
        appearance.append(&item("appearance_system", "System"))?;
        appearance.append(&item("appearance_light", "Light"))?;
        appearance.append(&item("appearance_dark", "Dark"))?;
        appearance.append(&item("appearance_nord", "Nord"))?;
        appearance.append(&item("appearance_solarized", "Solarized"))?;
        view.append(&appearance)?;
        view.append(&item("reload_theme", "Reload Theme"))?;
        menu.append(&view)?;

        let help = Submenu::new("Help", true);
        help.append(&item("shortcuts", "Keyboard Shortcuts"))?;
        menu.append(&help)?;
        menu.init_for_nsapp();
        Ok(NativeMenu {
            _menu: menu,
            recent,
            recent_items: Vec::new(),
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
        "close_current" => MenuAction::CloseCurrent,
        "show_files" => MenuAction::ShowFiles,
        "show_outline" => MenuAction::ShowOutline,
        "show_details" => MenuAction::ShowDetails,
        "appearance_system" => MenuAction::Appearance(AppearanceChoice::System),
        "appearance_light" => MenuAction::Appearance(AppearanceChoice::Light),
        "appearance_dark" => MenuAction::Appearance(AppearanceChoice::Dark),
        "appearance_nord" => MenuAction::Appearance(AppearanceChoice::Nord),
        "appearance_solarized" => MenuAction::Appearance(AppearanceChoice::Solarized),
        "reload_theme" => MenuAction::ReloadTheme,
        "shortcuts" => MenuAction::Shortcuts,
        _ => {
            let index = id.strip_prefix("recent:")?.parse::<usize>().ok()?;
            MenuAction::Recent(recents.get(index)?.clone())
        }
    };
    Some(action)
}
