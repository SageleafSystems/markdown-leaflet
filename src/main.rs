// SPDX-License-Identifier: GPL-3.0-or-later
mod actions;
mod app;
mod command;
mod config;
mod domain;
mod gutter;
mod layout;
mod platform;
#[cfg(test)]
mod testutil;
mod ui;

fn main() -> iced::Result {
    let invocation = domain::cli::parse(std::env::args().skip(1));
    if matches!(invocation, domain::cli::Invocation::Run(_)) {
        app::run()
    } else {
        std::process::exit(command::execute(&invocation));
    }
}
