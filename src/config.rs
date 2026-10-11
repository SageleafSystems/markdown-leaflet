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

/// User config, loaded once at startup from
/// `<config dir>/markdown-preview-rust/config.toml`. Currently just an
/// override list for `DEFAULT_IGNORED_DIRS`; grows if more settings show up.
#[derive(serde::Deserialize, Default, Clone)]
pub struct Config {
    /// Directory names to NOT ignore, overriding the default ignore list.
    #[serde(default)]
    pub(crate) include: Vec<String>,
}

impl Config {
    pub fn load() -> Self {
        let Some(mut path) = dirs::config_dir() else {
            return Self::default();
        };
        path.push("markdown-preview-rust/config.toml");

        std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| toml::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn ignores(&self, dir_name: &str) -> bool {
        DEFAULT_IGNORED_DIRS.contains(&dir_name) && !self.include.iter().any(|i| i == dir_name)
    }
}
