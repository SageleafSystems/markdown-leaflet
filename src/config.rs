// SPDX-License-Identifier: GPL-3.0-or-later
/// Directory names skipped by default when walking a folder — the usual
/// dependency/cache/build junk nobody wants scanned for Markdown. A user
/// can un-skip any of these via `include` in the config file.
const DEFAULT_IGNORED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".hg",
    ".svn",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".cache",
    "__pycache__",
    ".venv",
    "venv",
    "vendor",
    ".idea",
    ".vscode",
    "coverage",
    ".pytest_cache",
    ".mypy_cache",
    ".tox",
    ".gradle",
    ".terraform",
];

use crate::theme::{self, Appearance, AppearanceKind, Colors};
use iced::Color;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppearanceChoice {
    #[default]
    System,
    Light,
    Dark,
    Nord,
    Solarized,
}

impl AppearanceChoice {
    fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Nord => "nord",
            Self::Solarized => "solarized",
        }
    }
}

#[derive(Default, Clone, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeConfig {
    pub appearance: AppearanceChoice,
    pub light: PaletteOverrides,
    pub dark: PaletteOverrides,
    pub nord: PaletteOverrides,
    pub solarized: PaletteOverrides,
}

#[derive(Default, Clone, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PaletteOverrides {
    background: Option<String>,
    surface: Option<String>,
    surface_alt: Option<String>,
    border: Option<String>,
    text: Option<String>,
    text_muted: Option<String>,
    accent: Option<String>,
    on_accent: Option<String>,
    danger: Option<String>,
    warning: Option<String>,
    resize: Option<String>,
    file_icon: Option<String>,
    folder_icon: Option<String>,
    utility_icon: Option<String>,
}

impl PaletteOverrides {
    fn apply(&self, colors: &mut Colors) -> Result<(), String> {
        macro_rules! apply {
            ($($name:ident),+ $(,)?) => {
                $(if let Some(value) = &self.$name {
                    colors.$name = parse_color(value).map_err(|error| format!("{}: {error}", stringify!($name)))?;
                })+
            };
        }
        apply!(
            background,
            surface,
            surface_alt,
            border,
            text,
            text_muted,
            accent,
            on_accent,
            danger,
            warning,
            resize,
            file_icon,
            folder_icon,
            utility_icon
        );
        Ok(())
    }
}

fn parse_color(value: &str) -> Result<Color, String> {
    let hex = value
        .strip_prefix('#')
        .ok_or_else(|| format!("expected #RRGGBB, got {value}"))?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("expected #RRGGBB, got {value}"));
    }
    let component = |range| u8::from_str_radix(&hex[range], 16).expect("validated hex");
    Ok(Color::from_rgb8(
        component(0..2),
        component(2..4),
        component(4..6),
    ))
}

/// User config at `<config dir>/markdown-preview-rust/config.toml`.
#[derive(serde::Deserialize, Default, Clone)]
pub struct Config {
    /// Directory names to NOT ignore, overriding the default ignore list.
    #[serde(default)]
    pub(crate) include: Vec<String>,
    #[serde(default)]
    pub(crate) theme: ThemeConfig,
}

impl Config {
    pub fn path() -> Result<PathBuf, String> {
        dirs::config_dir()
            .map(|dir| dir.join("markdown-preview-rust/config.toml"))
            .ok_or_else(|| "No OS config directory is available".to_string())
    }

    pub fn load() -> Result<Self, String> {
        let path = Self::path()?;
        match std::fs::read_to_string(&path) {
            Ok(raw) => toml::from_str(&raw).map_err(|error| format!("{}: {error}", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    pub fn appearance(&self, system: AppearanceKind) -> Result<Appearance, String> {
        let kind = match self.theme.appearance {
            AppearanceChoice::System => system,
            AppearanceChoice::Light => AppearanceKind::Light,
            AppearanceChoice::Dark => AppearanceKind::Dark,
            AppearanceChoice::Nord => AppearanceKind::Nord,
            AppearanceChoice::Solarized => AppearanceKind::Solarized,
        };
        let mut active = match kind {
            AppearanceKind::Light => Appearance::LIGHT,
            AppearanceKind::Dark => Appearance::DARK,
            AppearanceKind::Nord => Appearance::NORD,
            AppearanceKind::Solarized => Appearance::SOLARIZED,
        };
        // Validate both palettes even when only one is currently visible.
        let mut light = theme::colors(Appearance::LIGHT);
        let mut dark = theme::colors(Appearance::DARK);
        let mut nord = theme::colors(Appearance::NORD);
        let mut solarized = theme::colors(Appearance::SOLARIZED);
        self.theme
            .light
            .apply(&mut light)
            .map_err(|error| format!("theme.light.{error}"))?;
        self.theme
            .dark
            .apply(&mut dark)
            .map_err(|error| format!("theme.dark.{error}"))?;
        self.theme
            .nord
            .apply(&mut nord)
            .map_err(|error| format!("theme.nord.{error}"))?;
        self.theme
            .solarized
            .apply(&mut solarized)
            .map_err(|error| format!("theme.solarized.{error}"))?;
        active.colors = match kind {
            AppearanceKind::Light => light,
            AppearanceKind::Dark => dark,
            AppearanceKind::Nord => nord,
            AppearanceKind::Solarized => solarized,
        };
        Ok(active)
    }

    pub fn save_appearance(choice: AppearanceChoice) -> Result<(), String> {
        let path = Self::path()?;
        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        let updated = update_appearance(&raw, choice)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        std::fs::write(&path, updated).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn ignores(&self, dir_name: &str) -> bool {
        DEFAULT_IGNORED_DIRS.contains(&dir_name) && !self.include.iter().any(|i| i == dir_name)
    }
}

fn update_appearance(raw: &str, choice: AppearanceChoice) -> Result<String, String> {
    let config: Config = toml::from_str(raw).map_err(|error| error.to_string())?;
    config.appearance(AppearanceKind::Dark)?;
    let mut doc = raw
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| error.to_string())?;
    if !doc.contains_key("theme") {
        doc["theme"] = toml_edit::Item::Table(toml_edit::Table::new());
    }
    let table = doc["theme"]
        .as_table_mut()
        .ok_or_else(|| "theme must be a TOML table".to_string())?;
    let decor = table
        .get("appearance")
        .and_then(toml_edit::Item::as_value)
        .map(|value| value.decor().clone());
    let mut appearance = toml_edit::value(choice.as_str());
    if let Some(decor) = decor {
        *appearance
            .as_value_mut()
            .expect("value was just constructed")
            .decor_mut() = decor;
    }
    table.insert("appearance", appearance);
    Ok(doc.to_string())
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn partial_palette_overrides_active_color_only() {
        let config: Config =
            toml::from_str("[theme]\nappearance = 'light'\n[theme.light]\nfile_icon = '#123456'\n")
                .unwrap();
        let active = config.appearance(AppearanceKind::Dark).unwrap();
        assert_eq!(active.kind, AppearanceKind::Light);
        assert_eq!(active.colors.file_icon, Color::from_rgb8(0x12, 0x34, 0x56));
        assert_eq!(
            active.colors.background,
            theme::colors(Appearance::LIGHT).background
        );
    }

    #[test]
    fn nord_and_solarized_choices_load_their_palettes_and_overrides() {
        let config: Config =
            toml::from_str("[theme]\nappearance = 'nord'\n[theme.nord]\naccent = '#123456'\n")
                .unwrap();
        let nord = config.appearance(AppearanceKind::Light).unwrap();
        assert_eq!(nord.kind, AppearanceKind::Nord);
        assert_eq!(nord.colors.accent, parse_color("#123456").unwrap());

        let config: Config = toml::from_str("[theme]\nappearance = 'solarized'\n").unwrap();
        let solarized = config.appearance(AppearanceKind::Dark).unwrap();
        assert_eq!(solarized.kind, AppearanceKind::Solarized);
        assert_eq!(
            solarized.colors.background,
            theme::colors(Appearance::SOLARIZED).background
        );
    }

    #[test]
    fn invalid_inactive_palette_is_reported() {
        let config: Config =
            toml::from_str("[theme]\nappearance = 'light'\n[theme.dark]\naccent = 'red'\n")
                .unwrap();
        assert!(
            config
                .appearance(AppearanceKind::Light)
                .unwrap_err()
                .contains("theme.dark.accent")
        );
    }

    #[test]
    fn changing_appearance_preserves_comments_and_scan_rules() {
        let raw = "# user's note\ninclude = ['target']\n\n[theme]\nappearance = 'system' # follow OS\n\n[theme.dark]\naccent = '#123456'\n";
        let updated = update_appearance(raw, AppearanceChoice::Light).unwrap();
        assert!(updated.contains("# user's note"));
        assert!(updated.contains("include = ['target']"));
        assert!(updated.contains("# follow OS"));
        assert!(updated.contains("accent = '#123456'"));
        let config: Config = toml::from_str(&updated).unwrap();
        assert_eq!(config.theme.appearance, AppearanceChoice::Light);
    }

    #[test]
    fn changing_appearance_creates_missing_theme_table_and_key() {
        for raw in ["", "[theme]\n", "[theme.dark]\naccent = '#123456'\n"] {
            let updated = update_appearance(raw, AppearanceChoice::Nord).unwrap();
            let config: Config = toml::from_str(&updated).unwrap();
            assert_eq!(config.theme.appearance, AppearanceChoice::Nord);
        }
    }

    #[test]
    fn changing_appearance_rejects_invalid_file() {
        assert!(
            update_appearance("[theme.dark]\naccent = 'red'\n", AppearanceChoice::Light).is_err()
        );
        assert!(update_appearance("[theme\n", AppearanceChoice::Light).is_err());
    }
}
