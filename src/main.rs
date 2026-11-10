// SPDX-License-Identifier: GPL-3.0-or-later
mod app;
mod config;
mod document;
mod folder;
mod icons;
#[cfg(target_os = "macos")]
mod native_menu;
mod outline;
mod press_area;
mod recent;
mod resize;
mod theme;
mod walk;

fn main() -> iced::Result {
    app::run()
}
