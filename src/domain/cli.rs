// SPDX-License-Identifier: GPL-3.0-or-later
//! Command-line grammar: what `markdown-leaflet <args>` asks for. Pure; `main` runs the result.

use crate::config::AppearanceChoice;
use std::ffi::OsString;
use std::path::PathBuf;

/// What a window launch is asked to open and how.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launch {
    pub path: Option<PathBuf>,
    /// `--theme`: this run only, never saved.
    pub theme: Option<AppearanceChoice>,
}

impl Launch {
    /// The arguments that reproduce this launch, for a detached child process.
    pub fn to_args(&self) -> Vec<OsString> {
        let mut args = Vec::new();
        if let Some(theme) = self.theme {
            args.extend(["--theme".into(), theme.as_str().into()]);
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
    /// Start the window in this process.
    Run(Launch),
    /// `--new-window`: start the window in a detached process and return.
    NewWindow(Launch),
    /// Print the config file's path.
    ConfigPath,
    Help,
    Version,
    /// Put the running binary on the user's PATH (and register it as a desktop app).
    InstallCli,
    /// Undo `InstallCli`.
    UninstallCli,
    /// Unusable arguments; the text says why.
    Invalid(String),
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
        Some(name) => AppearanceChoice::from_name(name)
            .ok_or_else(|| invalid(format!("unknown theme: {name}"))),
    }
}

/// Parses the arguments after the program name. `--` ends options, so a path may start with `-`.
/// Finder's `-psn_*` launch argument is ignored.
pub fn parse(args: impl IntoIterator<Item = String>) -> Invocation {
    let mut launch = Launch::default();
    let mut detach = false;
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
        match name {
            "--" => options_done = true,
            _ if name.starts_with("-psn_") => {}
            "-h" | "--help" => return Invocation::Help,
            "-v" | "-V" | "--version" => return Invocation::Version,
            "--install-cli" => return Invocation::InstallCli,
            "--uninstall-cli" => return Invocation::UninstallCli,
            "--config-path" => return Invocation::ConfigPath,
            "-n" | "--new-window" => detach = true,
            "--theme" => match parse_theme(args.next().as_deref()) {
                Ok(theme) => launch.theme = Some(theme),
                Err(invalid) => return invalid,
            },
            _ => match name.strip_prefix("--theme=") {
                Some(value) => match parse_theme(Some(value)) {
                    Ok(theme) => launch.theme = Some(theme),
                    Err(invalid) => return invalid,
                },
                None => return Invocation::Invalid(format!("unknown option: {arg}")),
            },
        }
    }
    if detach {
        Invocation::NewWindow(launch)
    } else {
        Invocation::Run(launch)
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
Options:\n  \
-n, --new-window     Open in a detached window and return to the shell\n      \
--theme <NAME>   Use a theme for this run only ({})\n      \
--config-path    Print the config file's path\n  \
-h, --help           Show this help\n  \
-v, -V, --version    Show the version\n\n\
To open a file or folder named install or uninstall, write ./install.\n",
        env!("CARGO_PKG_DESCRIPTION"),
        theme_names()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Invocation {
        parse(args.iter().map(|a| (*a).to_string()))
    }

    fn open(path: &str) -> Invocation {
        Invocation::Run(Launch {
            path: Some(path.into()),
            theme: None,
        })
    }

    #[test]
    fn no_arguments_starts_the_window() {
        assert_eq!(run(&[]), Invocation::Run(Launch::default()));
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
        assert_eq!(run(&["-psn_0_12345"]), Invocation::Run(Launch::default()));
    }

    #[test]
    fn help_names_every_flag() {
        let help = help_text();
        for flag in ["--help", "--version", "install", "uninstall"] {
            assert!(help.contains(flag), "{flag}");
        }
    }

    #[test]
    fn theme_takes_a_name_or_an_equals_form() {
        let themed = |path: Option<&str>| {
            Invocation::Run(Launch {
                path: path.map(Into::into),
                theme: Some(AppearanceChoice::Paper),
            })
        };
        assert_eq!(run(&["--theme", "paper"]), themed(None));
        assert_eq!(run(&["--theme=paper", "a.md"]), themed(Some("a.md")));
        assert_eq!(run(&["a.md", "--theme", "paper"]), themed(Some("a.md")));
    }

    #[test]
    fn a_bad_or_missing_theme_lists_the_choices() {
        for args in [&["--theme", "neon"][..], &["--theme"], &["--theme="]] {
            let Invocation::Invalid(why) = run(args) else {
                panic!("{args:?}")
            };
            assert!(why.contains("slate") && why.contains("paper"), "{why}");
        }
    }

    #[test]
    fn new_window_wraps_the_launch() {
        let launch = Launch {
            path: Some("a.md".into()),
            theme: None,
        };
        assert_eq!(run(&["-n", "a.md"]), Invocation::NewWindow(launch.clone()));
        assert_eq!(
            run(&["a.md", "--new-window"]),
            Invocation::NewWindow(launch)
        );
    }

    #[test]
    fn config_path_is_a_command() {
        assert_eq!(run(&["--config-path"]), Invocation::ConfigPath);
    }

    #[test]
    fn a_child_gets_the_same_launch_back() {
        let launch = Launch {
            path: Some("-odd.md".into()),
            theme: Some(AppearanceChoice::Slate),
        };
        let args: Vec<String> = launch
            .to_args()
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(parse(args), Invocation::Run(launch));
    }
}
