// SPDX-License-Identifier: GPL-3.0-or-later
mod palette;

pub use palette::{PaletteError, PaletteOverrides, ParsedPalette, ParsedTheme, Rgb};

use crate::domain::walk::ScanRules;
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

/// A palette override that failed to parse, named by its palette.
#[derive(Debug, thiserror::Error)]
#[error("theme.{palette}.{source}")]
pub struct ThemeError {
    pub palette: &'static str,
    pub source: PaletteError,
}

/// Why the config file could not be read, validated, or saved.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("No OS config directory is available")]
    NoConfigDir,
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{}: {source}", path.display())]
    Parse {
        path: PathBuf,
        source: Box<UpdateError>,
    },
    #[error(transparent)]
    Theme(#[from] ThemeError),
}

/// Why a config document could not be parsed or edited.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("{0}")]
    Toml(#[from] toml::de::Error),
    #[error("{0}")]
    Edit(#[from] toml_edit::TomlError),
    #[error("theme must be a TOML table")]
    ThemeNotTable,
    #[error(transparent)]
    Theme(#[from] ThemeError),
}

impl ThemeConfig {
    /// Validates every palette, even those not currently visible.
    pub fn parse(&self) -> Result<ParsedTheme, ThemeError> {
        let parse = |palette: &'static str, overrides: &PaletteOverrides| {
            overrides
                .parse()
                .map_err(|source| ThemeError { palette, source })
        };
        Ok(ParsedTheme {
            light: parse("light", &self.light)?,
            dark: parse("dark", &self.dark)?,
            nord: parse("nord", &self.nord)?,
            solarized: parse("solarized", &self.solarized)?,
        })
    }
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
    pub fn path() -> Result<PathBuf, ConfigError> {
        dirs::config_dir()
            .map(|dir| dir.join("markdown-preview-rust/config.toml"))
            .ok_or(ConfigError::NoConfigDir)
    }

    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path()?;
        match std::fs::read_to_string(&path) {
            Ok(raw) => toml::from_str(&raw).map_err(|source| ConfigError::Parse {
                path,
                source: Box::new(source.into()),
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(ConfigError::Io { path, source }),
        }
    }

    pub fn save_appearance(choice: AppearanceChoice) -> Result<(), ConfigError> {
        let path = Self::path()?;
        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(source) => return Err(ConfigError::Io { path, source }),
        };
        let updated = match update_appearance(&raw, choice) {
            Ok(updated) => updated,
            Err(source) => {
                return Err(ConfigError::Parse {
                    path,
                    source: Box::new(source),
                });
            }
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        std::fs::write(&path, updated).map_err(|source| ConfigError::Io { path, source })
    }

    pub fn scan_rules(&self) -> ScanRules {
        ScanRules::new(self.include.clone())
    }
}

fn update_appearance(raw: &str, choice: AppearanceChoice) -> Result<String, UpdateError> {
    let config: Config = toml::from_str(raw)?;
    config.theme.parse()?;
    let mut doc = raw.parse::<toml_edit::DocumentMut>()?;
    if !doc.contains_key("theme") {
        doc["theme"] = toml_edit::Item::Table(toml_edit::Table::new());
    }
    let table = doc["theme"]
        .as_table_mut()
        .ok_or(UpdateError::ThemeNotTable)?;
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
mod tests {
    use super::*;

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
