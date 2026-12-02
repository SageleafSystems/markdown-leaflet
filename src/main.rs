// SPDX-License-Identifier: GPL-3.0-or-later
mod actions;
mod app;
mod command;
mod config;
mod domain;
mod gutter;
mod layout;
mod logging;
mod platform;
mod plugin;
mod process;
#[cfg(test)]
mod testutil;
mod ui;

use domain::cli::Invocation;
use logging::LogOptions;

fn logging_options(log: &LogOptions, invocation: &Invocation) -> logging::Options {
    // A detached child has no terminal worth writing to, even though it otherwise runs exactly
    // like a foreground `Run` (issue #83 §5.3/§5.4).
    let terminal = matches!(invocation, Invocation::Run(..)) && !log.child_of_detach;
    // `[logging].verbosity` sets the default; `--log-verbosity` overrides it for this run, same
    // CLI-wins precedence `--log-level` has over `RUST_LOG`. A config load failure (missing
    // file, bad TOML) falls back to `Verbosity::default()` rather than blocking startup --
    // logging must come up even when the config is broken.
    let config_verbosity = config::Config::load()
        .map(|config| config.logging.verbosity)
        .unwrap_or_default();
    logging::Options {
        cli_level: log.level.map(|level| level.as_str().to_string()),
        format: log.format.unwrap_or_default(),
        verbosity: log.verbosity.unwrap_or(config_verbosity),
        file_logging: log.file_logging.clone(),
        quiet: log.quiet,
        terminal,
    }
}

fn main() -> iced::Result {
    let invocation = domain::cli::parse(std::env::args().skip(1));
    // Logging initializes first, before anything else runs, so even an `Invalid` invocation's
    // diagnostics (printed by `command::execute`) are backed by a real log file (issue #83
    // §8: "at the earliest practical point in application startup"). `_guard` must outlive the
    // process — dropping it early would lose buffered log lines on exit.
    let default_log = LogOptions::default();
    let log = invocation.log_options().unwrap_or(&default_log);
    let _guard = logging::init(&logging_options(log, &invocation));

    tracing::info!(context = "app", "markdown-leaflet starting");

    match invocation {
        Invocation::Run(..) => {
            let result = app::run();
            if let Err(error) = &result {
                tracing::error!(context = "app", %error, "application initialization failed");
            }
            tracing::info!(context = "app", "markdown-leaflet shutting down");
            result
        }
        other => std::process::exit(command::execute(&other)),
    }
}
