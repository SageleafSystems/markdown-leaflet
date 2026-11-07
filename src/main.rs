mod app;
mod config;
mod document;
mod folder;
mod icons;
mod outline;
mod recent;
mod theme;
mod walk;

fn main() -> iced::Result {
    app::run()
}
