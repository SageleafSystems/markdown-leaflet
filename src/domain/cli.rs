// SPDX-License-Identifier: GPL-3.0-or-later
//! Command-line grammar: what `markdown-leaflet <args>` asks for. Pure; `main` runs the result.
//!
//! Logging flag names (`LogLevel`, `LogFormat`, `LogOptions`) live in `logging`, and process
//! launch mode (`Mode`, `detached_child_args`) lives in `process` — this module only parses the
//! top-level `Invocation`/`Launch` grammar and dispatches to those types, so it keeps one reason
//! to change rather than three.

use crate::config::AppearanceChoice;
use crate::domain::git_mock::GitStatusPreset;
use crate::logging::{FileLogging, LogFormat, LogLevel, LogOptions, Verbosity};
use crate::process::Mode;
use std::ffi::OsString;
use std::path::PathBuf;

/// What a window launch is asked to open and how.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launch {
    pub path: Option<PathBuf>,
    /// `--theme`: this run only, never saved.
    pub theme: Option<AppearanceChoice>,
    /// `--__ml-mock-git-status`: hidden dev flag (`domain::git_mock`) that replaces the real
    /// `domain::git::status` query with a canned preset, for visually exercising the footer and
    /// its menu without a real repository in every state.
    pub mock_git_status: Option<GitStatusPreset>,
}

impl Launch {
    /// The arguments that reproduce this launch, for a detached child process.
    pub fn to_args(&self) -> Vec<OsString> {
        let mut args = Vec::new();
        if let Some(theme) = self.theme {
            args.extend(["--theme".into(), theme.as_str().into()]);
        }
        if let Some((name, _)) = GitStatusPreset::ALL
            .iter()
            .find(|(_, preset)| Some(*preset) == self.mock_git_status)
        {
            args.extend(["--__ml-mock-git-status".into(), (*name).into()]);
        }
        if let Some(path) = &self.path {
            args.extend(["--".into(), path.clone().into_os_string()]);
        }
        args
    }
}

/// What one invocation of the program should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invocation {
    /// Run the window in this process (`--foreground`, a debug build's default, or the relaunch
    /// of a detached child).
    Run(Launch, LogOptions),
    /// Start the window in a detached process and return (`--detached`/`-n`/`--new-window`, a
    /// release build's default).
    Detach(Launch, LogOptions),
    /// Print the config file's path.
    ConfigPath,
    /// Print the log directory's path.
    ShowLogPath,
    Help,
    Version,
    /// Put the running binary on the user's PATH (and register it as a desktop app).
    InstallCli,
    /// Undo `InstallCli`.
    UninstallCli,
    /// Unusable arguments; the text says why.
    Invalid(String),
}

impl Invocation {
    /// The logging flags this invocation carries, for `Run` and `Detach`.
    pub fn log_options(&self) -> Option<&LogOptions> {
        match self {
            Self::Run(_, log) | Self::Detach(_, log) => Some(log),
            _ => None,
        }
    }
}

fn theme_names() -> String {
    AppearanceChoice::ALL
        .map(AppearanceChoice::as_str)
        .join(", ")
}

fn parse_theme(name: Option<&str>) -> Result<AppearanceChoice, Invocation> {
    let invalid = |why: String| Invocation::Invalid(format!("{why} (one of: {})", theme_names()));
    match name {
        None => Err(invalid("--theme needs a name".into())),
        Some(name) => AppearanceChoice::ALL
            .into_iter()
            .find(|choice| choice.as_str() == name)
            .ok_or_else(|| invalid(format!("unknown theme: {name}"))),
    }
}

fn parse_log_level(name: Option<&str>) -> Result<LogLevel, Invocation> {
    let invalid =
        |why: String| Invocation::Invalid(format!("{why} (one of: {})", LogLevel::names()));
    match name {
        None => Err(invalid("--log-level needs a level".into())),
        Some(name) => {
            LogLevel::from_name(name).ok_or_else(|| invalid(format!("unknown log level: {name}")))
        }
    }
}

fn parse_log_format(name: Option<&str>) -> Result<LogFormat, Invocation> {
    let invalid =
        |why: String| Invocation::Invalid(format!("{why} (one of: {})", LogFormat::names()));
    match name {
        None => Err(invalid("--log-format needs a format".into())),
        Some(name) => {
            LogFormat::from_name(name).ok_or_else(|| invalid(format!("unknown log format: {name}")))
        }
    }
}

fn parse_mock_git_status(name: Option<&str>) -> Result<GitStatusPreset, Invocation> {
    let invalid =
        |why: String| Invocation::Invalid(format!("{why} (one of: {})", GitStatusPreset::names()));
    match name {
        None => Err(invalid("--__ml-mock-git-status needs a preset name".into())),
        Some(name) => GitStatusPreset::from_name(name)
            .ok_or_else(|| invalid(format!("unknown git status preset: {name}"))),
    }
}

fn parse_log_verbosity(name: Option<&str>) -> Result<Verbosity, Invocation> {
    let invalid =
        |why: String| Invocation::Invalid(format!("{why} (one of: {})", Verbosity::names()));
    match name {
        None => Err(invalid("--log-verbosity needs a verbosity".into())),
        Some(name) => Verbosity::from_name(name)
            .ok_or_else(|| invalid(format!("unknown log verbosity: {name}"))),
    }
}

/// Parses the arguments after the program name. `--` ends options, so a path may start with `-`.
/// Finder's `-psn_*` launch argument is ignored.
pub fn parse(args: impl IntoIterator<Item = String>) -> Invocation {
    let mut launch = Launch::default();
    let mut log = LogOptions::default();
    let mut mode: Option<Mode> = None;
    let mut options_done = false;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let name = arg.as_str();
        if options_done || !name.starts_with('-') || name == "-" {
            if !options_done && launch.path.is_none() && name == "install" {
                return Invocation::InstallCli;
            }
            if !options_done && launch.path.is_none() && name == "uninstall" {
                return Invocation::UninstallCli;
            }
            if launch.path.replace(PathBuf::from(&arg)).is_some() {
                return Invocation::Invalid("only one file or folder may be given".into());
            }
            continue;
        }
        let set_mode = |mode: &mut Option<Mode>, new: Mode| -> Option<Invocation> {
            if mode.is_some_and(|current| current != new) {
                return Some(Invocation::Invalid(
                    "--foreground and --detached are mutually exclusive".into(),
                ));
            }
            *mode = Some(new);
            None
        };
        match name {
            "--" => options_done = true,
            _ if name.starts_with("-psn_") => {}
            "-h" | "--help" => return Invocation::Help,
            "-v" | "-V" | "--version" => return Invocation::Version,
            "--install-cli" => return Invocation::InstallCli,
            "--uninstall-cli" => return Invocation::UninstallCli,
            "--config-path" => return Invocation::ConfigPath,
            "--show-log-path" => return Invocation::ShowLogPath,
            "--foreground" => {
                if let Some(invalid) = set_mode(&mut mode, Mode::Foreground) {
                    return invalid;
                }
            }
            "-n" | "--new-window" | "--detached" => {
                if let Some(invalid) = set_mode(&mut mode, Mode::Detached) {
                    return invalid;
                }
            }
            // Hidden: marks the relaunch a detached parent spawns, so it runs in this process
            // (never recursively re-detaching) and its logs are known to have no terminal
            // behind them. Not documented in `--help`.
            "--__ml-child" => {
                log.child_of_detach = true;
                if let Some(invalid) = set_mode(&mut mode, Mode::Foreground) {
                    return invalid;
                }
            }
            "--theme" => match parse_theme(args.next().as_deref()) {
                Ok(theme) => launch.theme = Some(theme),
                Err(invalid) => return invalid,
            },
            // Hidden dev flag (domain::git_mock): not documented in --help.
            "--__ml-mock-git-status" => match parse_mock_git_status(args.next().as_deref()) {
                Ok(preset) => launch.mock_git_status = Some(preset),
                Err(invalid) => return invalid,
            },
            "--log-level" => match parse_log_level(args.next().as_deref()) {
                Ok(level) => log.level = Some(level),
                Err(invalid) => return invalid,
            },
            "--log-format" => match parse_log_format(args.next().as_deref()) {
                Ok(format) => log.format = Some(format),
                Err(invalid) => return invalid,
            },
            "--log-verbosity" => match parse_log_verbosity(args.next().as_deref()) {
                Ok(verbosity) => log.verbosity = Some(verbosity),
                Err(invalid) => return invalid,
            },
            "--log-file" => match args.next() {
                Some(path) => log.file_logging = FileLogging::Explicit(PathBuf::from(path)),
                None => return Invocation::Invalid("--log-file needs a path".into()),
            },
            "--no-file-log" => log.file_logging = FileLogging::Disabled,
            "--quiet" => log.quiet = true,
            _ => match name.strip_prefix("--theme=") {
                Some(value) => match parse_theme(Some(value)) {
                    Ok(theme) => launch.theme = Some(theme),
                    Err(invalid) => return invalid,
                },
                None => match name.strip_prefix("--__ml-mock-git-status=") {
                    Some(value) => match parse_mock_git_status(Some(value)) {
                        Ok(preset) => launch.mock_git_status = Some(preset),
                        Err(invalid) => return invalid,
                    },
                    None => match name.strip_prefix("--log-level=") {
                        Some(value) => match parse_log_level(Some(value)) {
                            Ok(level) => log.level = Some(level),
                            Err(invalid) => return invalid,
                        },
                        None => match name.strip_prefix("--log-format=") {
                            Some(value) => match parse_log_format(Some(value)) {
                                Ok(format) => log.format = Some(format),
                                Err(invalid) => return invalid,
                            },
                            None => match name.strip_prefix("--log-verbosity=") {
                                Some(value) => match parse_log_verbosity(Some(value)) {
                                    Ok(verbosity) => log.verbosity = Some(verbosity),
                                    Err(invalid) => return invalid,
                                },
                                None => match name.strip_prefix("--log-file=") {
                                    Some(value) => {
                                        log.file_logging =
                                            FileLogging::Explicit(PathBuf::from(value));
                                    }
                                    None => {
                                        return Invocation::Invalid(format!(
                                            "unknown option: {arg}"
                                        ));
                                    }
                                },
                            },
                        },
                    },
                },
            },
        }
    }
    // A debug build (`cargo run`) defaults to foreground, so the fast local dev loop keeps
    // streaming to the terminal; the installed release binary defaults to detached, per the
    // issue's own recommendation (§10 "Engineering recommendation").
    match mode.unwrap_or(if cfg!(debug_assertions) {
        Mode::Foreground
    } else {
        Mode::Detached
    }) {
        Mode::Foreground => Invocation::Run(launch, log),
        Mode::Detached => Invocation::Detach(launch, log),
    }
}

pub fn version_text() -> String {
    format!("markdown-leaflet {}", env!("CARGO_PKG_VERSION"))
}

pub fn help_text() -> String {
    format!(
        "{}\n\n\
Usage: markdown-leaflet [OPTIONS] [FILE|FOLDER]\n       \
markdown-leaflet <COMMAND>\n\n\
Commands:\n  \
install      Add markdown-leaflet to your PATH (and the app menu on Linux)\n  \
uninstall    Remove what install added\n\n\
Execution:\n  \
-n, --new-window     Open in a detached window and return to the shell\n      \
--detached       Same as --new-window; the default for an installed release build\n      \
--foreground     Stay attached to this terminal; the default for `cargo run`\n\n\
Logging:\n      \
--log-level <LEVEL>          {}\n      \
--log-format <FORMAT>        {}\n      \
--log-verbosity <VERBOSITY>  {} (default: terse)\n      \
--log-file <PATH>            Write logs to this file instead of the default log directory\n      \
--no-file-log                Disable persistent file logging\n      \
--quiet                      Suppress non-error terminal output\n\n\
Diagnostics:\n      \
--show-log-path  Print the log directory and exit\n      \
--theme <NAME>   Use a theme for this run only ({})\n      \
--config-path    Print the config file's path\n  \
-h, --help           Show this help\n  \
-v, -V, --version    Show the version\n\n\
To open a file or folder named install or uninstall, write ./install.\n",
        env!("CARGO_PKG_DESCRIPTION"),
        LogLevel::names(),
        LogFormat::names(),
        Verbosity::names(),
        theme_names()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::detached_child_args;

    fn run(args: &[&str]) -> Invocation {
        parse(args.iter().map(|a| (*a).to_string()))
    }

    fn open(path: &str) -> Invocation {
        Invocation::Run(
            Launch {
                path: Some(path.into()),
                theme: None,
                mock_git_status: None,
            },
            LogOptions::default(),
        )
    }

    #[test]
    fn no_arguments_starts_the_window() {
        assert_eq!(
            run(&[]),
            Invocation::Run(Launch::default(), LogOptions::default())
        );
    }

    #[test]
    fn a_path_is_opened() {
        assert_eq!(run(&["notes.md"]), open("notes.md"));
    }

    #[test]
    fn flags_select_their_commands() {
        assert_eq!(run(&["-h"]), Invocation::Help);
        assert_eq!(run(&["--help"]), Invocation::Help);
        assert_eq!(run(&["-V"]), Invocation::Version);
        assert_eq!(run(&["-v"]), Invocation::Version);
        assert_eq!(run(&["--version"]), Invocation::Version);
        assert_eq!(run(&["--install-cli"]), Invocation::InstallCli);
        assert_eq!(run(&["--uninstall-cli"]), Invocation::UninstallCli);
    }

    #[test]
    fn install_and_uninstall_subcommands() {
        assert_eq!(run(&["install"]), Invocation::InstallCli);
        assert_eq!(run(&["uninstall"]), Invocation::UninstallCli);
    }

    #[test]
    fn a_dotted_path_named_install_is_a_path() {
        assert_eq!(run(&["./install"]), open("./install"));
        assert_eq!(run(&["--", "install"]), open("install"));
    }

    #[test]
    fn unknown_option_is_invalid() {
        assert_eq!(
            run(&["--nope"]),
            Invocation::Invalid("unknown option: --nope".into())
        );
    }

    #[test]
    fn two_paths_are_invalid() {
        assert!(matches!(run(&["a.md", "b.md"]), Invocation::Invalid(_)));
    }

    #[test]
    fn double_dash_allows_a_dashed_path() {
        assert_eq!(run(&["--", "-odd.md"]), open("-odd.md"));
    }

    #[test]
    fn a_lone_dash_is_a_path() {
        assert_eq!(run(&["-"]), open("-"));
    }

    #[test]
    fn finder_launch_argument_is_ignored() {
        assert_eq!(
            run(&["-psn_0_12345"]),
            Invocation::Run(Launch::default(), LogOptions::default())
        );
    }

    #[test]
    fn help_names_every_flag() {
        let help = help_text();
        for flag in [
            "--help",
            "--version",
            "install",
            "uninstall",
            "--foreground",
            "--detached",
            "--log-level",
            "--log-format",
            "--log-verbosity",
            "--log-file",
            "--no-file-log",
            "--quiet",
            "--show-log-path",
        ] {
            assert!(help.contains(flag), "{flag}");
        }
        assert!(
            !help.contains("__ml-child"),
            "the internal child marker must stay out of --help"
        );
    }

    #[test]
    fn theme_takes_a_name_or_an_equals_form() {
        let themed = |path: Option<&str>| {
            Invocation::Run(
                Launch {
                    path: path.map(Into::into),
                    theme: Some(AppearanceChoice::Light),
                    mock_git_status: None,
                },
                LogOptions::default(),
            )
        };
        assert_eq!(run(&["--theme", "light"]), themed(None));
        assert_eq!(run(&["--theme=light", "a.md"]), themed(Some("a.md")));
        assert_eq!(run(&["a.md", "--theme", "light"]), themed(Some("a.md")));
    }

    #[test]
    fn a_bad_or_missing_theme_lists_the_choices() {
        for args in [&["--theme", "neon"][..], &["--theme"], &["--theme="]] {
            let Invocation::Invalid(why) = run(args) else {
                panic!("{args:?}")
            };
            assert!(why.contains("light") && why.contains("dark"), "{why}");
            assert!(!why.contains("slate") && !why.contains("paper"), "{why}");
        }
    }

    #[test]
    fn mock_git_status_flag_takes_a_name_or_an_equals_form() {
        let mocked = |path: Option<&str>| {
            Invocation::Run(
                Launch {
                    path: path.map(Into::into),
                    theme: None,
                    mock_git_status: Some(GitStatusPreset::Diverged),
                },
                LogOptions::default(),
            )
        };
        assert_eq!(run(&["--__ml-mock-git-status", "diverged"]), mocked(None));
        assert_eq!(
            run(&["--__ml-mock-git-status=diverged", "a.md"]),
            mocked(Some("a.md"))
        );
    }

    #[test]
    fn a_bad_or_missing_mock_git_status_lists_the_presets() {
        for args in [
            &["--__ml-mock-git-status", "not-a-preset"][..],
            &["--__ml-mock-git-status"],
        ] {
            let Invocation::Invalid(why) = run(args) else {
                panic!("{args:?}")
            };
            assert!(why.contains("clean") && why.contains("diverged"), "{why}");
        }
    }

    #[test]
    fn mock_git_status_round_trips_through_a_detached_relaunch() {
        let launch = Launch {
            path: Some("a.md".into()),
            theme: None,
            mock_git_status: Some(GitStatusPreset::Unborn),
        };
        let args: Vec<String> = launch
            .to_args()
            .into_iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            run(&args.iter().map(String::as_str).collect::<Vec<_>>()),
            Invocation::Run(launch, LogOptions::default())
        );
    }

    #[test]
    fn detached_wraps_the_launch() {
        let launch = Launch {
            path: Some("a.md".into()),
            theme: None,
            mock_git_status: None,
        };
        let detach = |launch: Launch| Invocation::Detach(launch, LogOptions::default());
        assert_eq!(run(&["-n", "a.md"]), detach(launch.clone()));
        assert_eq!(run(&["a.md", "--new-window"]), detach(launch.clone()));
        assert_eq!(run(&["a.md", "--detached"]), detach(launch));
    }

    #[test]
    fn foreground_and_detached_are_mutually_exclusive() {
        for args in [&["--foreground", "--detached"][..], &["-n", "--foreground"]] {
            assert!(matches!(run(args), Invocation::Invalid(_)), "{args:?}");
        }
    }

    #[test]
    fn config_path_is_a_command() {
        assert_eq!(run(&["--config-path"]), Invocation::ConfigPath);
    }

    #[test]
    fn show_log_path_is_a_command() {
        assert_eq!(run(&["--show-log-path"]), Invocation::ShowLogPath);
    }

    #[test]
    fn log_flags_are_parsed() {
        let log = LogOptions {
            level: Some(LogLevel::Debug),
            format: Some(LogFormat::Json),
            verbosity: Some(Verbosity::Verbose),
            file_logging: FileLogging::Explicit("/tmp/x.log".into()),
            quiet: true,
            child_of_detach: false,
        };
        assert_eq!(
            run(&[
                "--log-level",
                "debug",
                "--log-format",
                "json",
                "--log-verbosity",
                "verbose",
                "--log-file",
                "/tmp/x.log",
                "--quiet",
            ]),
            Invocation::Run(Launch::default(), log)
        );
    }

    #[test]
    fn a_bad_log_level_or_format_lists_the_choices() {
        let Invocation::Invalid(why) = run(&["--log-level", "verbose"]) else {
            panic!()
        };
        assert!(why.contains("trace") && why.contains("info"), "{why}");
        let Invocation::Invalid(why) = run(&["--log-format", "xml"]) else {
            panic!()
        };
        assert!(why.contains("text") && why.contains("json"), "{why}");
    }

    #[test]
    fn log_verbosity_takes_a_name_or_an_equals_form() {
        let verbose = LogOptions {
            verbosity: Some(Verbosity::Verbose),
            ..LogOptions::default()
        };
        assert_eq!(
            run(&["--log-verbosity", "verbose"]),
            Invocation::Run(Launch::default(), verbose.clone())
        );
        assert_eq!(
            run(&["--log-verbosity=verbose"]),
            Invocation::Run(Launch::default(), verbose)
        );
    }

    #[test]
    fn a_bad_log_verbosity_lists_the_choices() {
        let Invocation::Invalid(why) = run(&["--log-verbosity", "chatty"]) else {
            panic!()
        };
        assert!(why.contains("terse") && why.contains("verbose"), "{why}");
    }

    #[test]
    fn the_hidden_child_marker_forces_foreground_and_is_not_recursive() {
        let log = LogOptions {
            child_of_detach: true,
            ..LogOptions::default()
        };
        assert_eq!(
            run(&["--__ml-child", "a.md"]),
            Invocation::Run(
                Launch {
                    path: Some("a.md".into()),
                    theme: None,
                    mock_git_status: None,
                },
                log
            )
        );
    }

    #[test]
    fn a_child_gets_the_same_launch_back() {
        let launch = Launch {
            path: Some("-odd.md".into()),
            theme: Some(AppearanceChoice::Dark),
            mock_git_status: None,
        };
        let args: Vec<String> = launch
            .to_args()
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(parse(args), Invocation::Run(launch, LogOptions::default()));
    }

    #[test]
    fn detached_child_args_relaunch_as_a_foreground_run_with_the_same_log_options() {
        let launch = Launch {
            path: Some("a.md".into()),
            theme: Some(AppearanceChoice::Dark),
            mock_git_status: None,
        };
        let log = LogOptions {
            level: Some(LogLevel::Trace),
            format: Some(LogFormat::Json),
            verbosity: Some(Verbosity::Verbose),
            file_logging: FileLogging::Disabled,
            quiet: false,
            child_of_detach: false,
        };
        let args: Vec<String> = detached_child_args(&launch, &log)
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let expect_log = LogOptions {
            child_of_detach: true,
            ..log
        };
        assert_eq!(parse(args), Invocation::Run(launch, expect_log));
    }
}
