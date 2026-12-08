// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared `tracing` setup: one subscriber, installed once in `main`, writing human-readable or
//! JSON events to the terminal (foreground only) and to a rotating file (always, unless
//! `--no-file-log`).
//!
//! Every call site names its subsystem with a `context` field — `api`, `app`, `cli`, `config`,
//! `fs`, `git`, `render`, `ui`, `watcher`, `window` — per issue #83 §3.2, e.g.:
//! `tracing::warn!(context = "fs", path = %path.display(), error = %err, "could not open");`
//! This module only wires the subscriber; it does not define a type for the context names, since
//! `tracing`'s fields are already a stable, structured place for them.

pub mod rotation;

use std::ffi::OsString;
use std::path::PathBuf;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer, Registry, fmt};

/// `tracing`'s level names, as `--log-level` and the hidden child relaunch take them. Owned here
/// (not `domain::cli`) since the names and their meaning are this module's concern; `domain::cli`
/// only parses the flag into this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    const ALL: [Self; 5] = [
        Self::Error,
        Self::Warn,
        Self::Info,
        Self::Debug,
        Self::Trace,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.as_str() == name)
    }

    pub fn names() -> String {
        Self::ALL.map(Self::as_str).join(", ")
    }
}

/// `--log-format`: human-readable text (the default) or one JSON object per event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFormat {
    #[default]
    Text,
    Json,
}

impl LogFormat {
    const ALL: [Self; 2] = [Self::Text, Self::Json];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Json => "json",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.as_str() == name)
    }

    pub fn names() -> String {
        Self::ALL.map(Self::as_str).join(", ")
    }
}

/// `--log-verbosity` (and the `[logging]` config table's `verbosity` key): how much detail a
/// *text*-format line shows. This is independent of both `LogLevel` (a severity filter: which
/// events get logged at all) and `LogFormat` (text vs. JSON wire shape) -- it only controls how
/// a text line renders whatever already passed those two.
///
/// `LogFormat::Json` always includes every structured field regardless of this setting: JSON
/// consumers want the structured data, and the fields are cheap to include once they're already
/// being serialized. Verbosity only shapes human-readable text output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verbosity {
    /// One line per event: timestamp, level, `[context]`, message -- nothing else. Structured
    /// fields attached to the call (`path = ..`, `error = ..`) are still recorded by the
    /// subscriber (and still shown in JSON, and still shown at `Verbose`); they're just not
    /// rendered inline here. This is the default: the plain field dump tracing-subscriber's
    /// stock formatter produces was reported as too noisy to read by default (issue #83), and
    /// matches the one-liner shape of the issue's own §3.2 example log.
    #[default]
    Terse,
    /// Every structured field appended after the message, as `key=value` pairs -- the original
    /// (pre-verbosity) text behavior. Opt in for debugging.
    Verbose,
}

/// An unrecognized `[logging]` `verbosity` value (a typo, a future name this build predates)
/// falls back to `Terse` and logs the unrecognized value, rather than failing the whole config
/// file — the same policy `AppearanceChoice`'s `Deserialize` impl uses for `theme.appearance`.
impl<'de> serde::Deserialize<'de> for Verbosity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from_name(&raw).unwrap_or_else(|| {
            println!(
                "markdown-leaflet: unrecognized logging.verbosity {raw:?}, falling back to terse"
            );
            Self::Terse
        }))
    }
}

impl Verbosity {
    const ALL: [Self; 2] = [Self::Terse, Self::Verbose];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Terse => "terse",
            Self::Verbose => "verbose",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|verbosity| verbosity.as_str() == name)
    }

    pub fn names() -> String {
        Self::ALL.map(Self::as_str).join(", ")
    }
}

/// `--log-file`/`--no-file-log`: whether file logging happens, and where. An enum rather than an
/// `Option<PathBuf>` plus a bool so "an explicit file AND disabled" can't be represented — the
/// two flags used to be independent fields, which made that illegal combination constructible.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FileLogging {
    /// Neither flag given: the rotating file in `log_dir()`.
    #[default]
    Default,
    /// `--log-file <PATH>`: this exact file, no rotation.
    Explicit(PathBuf),
    /// `--no-file-log`.
    Disabled,
}

/// Logging flags, carried on both `Run` and `Detach` so a detached child relaunch replays
/// exactly what the user asked for (see `process::detached_child_args`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogOptions {
    pub level: Option<LogLevel>,
    pub format: Option<LogFormat>,
    pub verbosity: Option<Verbosity>,
    pub file_logging: FileLogging,
    pub quiet: bool,
    /// Set only by the hidden `--__ml-child` marker a detached launch passes to its child.
    /// Never set by a user-typed argument, and never printed in `--help` (issue #83 §8: "keep
    /// this implementation detail out of public help output").
    pub child_of_detach: bool,
}

impl LogOptions {
    /// The arguments a detached parent passes to its child so the child's own logging honors
    /// the same flags the user asked for. Does not include the hidden child marker itself —
    /// `process::detached_child_args` adds that.
    pub fn to_args(&self) -> Vec<OsString> {
        let mut args = Vec::new();
        if let Some(level) = self.level {
            args.extend(["--log-level".into(), level.as_str().into()]);
        }
        if let Some(format) = self.format {
            args.extend(["--log-format".into(), format.as_str().into()]);
        }
        if let Some(verbosity) = self.verbosity {
            args.extend(["--log-verbosity".into(), verbosity.as_str().into()]);
        }
        match &self.file_logging {
            FileLogging::Default => {}
            FileLogging::Explicit(path) => {
                args.extend(["--log-file".into(), path.clone().into_os_string()]);
            }
            FileLogging::Disabled => args.push("--no-file-log".into()),
        }
        if self.quiet {
            args.push("--quiet".into());
        }
        args
    }
}

/// Fully resolved logging configuration for one process, built in `main` from `LogOptions` plus
/// what the chosen `Invocation` implies (`terminal`: is there a terminal worth writing to).
#[derive(Debug, Clone)]
pub struct Options {
    /// `--log-level`, already as an `EnvFilter` directive string (e.g. `"debug"`). `None` falls
    /// back to `RUST_LOG`, then to `info` — CLI takes precedence over the environment, per
    /// issue #83 §6.
    pub cli_level: Option<String>,
    pub format: LogFormat,
    /// Resolved from `--log-verbosity`, falling back to the `[logging]` config table, falling
    /// back to `Verbosity::default()` -- `main` does that resolution, same CLI-wins-over-config
    /// precedence as `cli_level` over `RUST_LOG`.
    pub verbosity: Verbosity,
    pub file_logging: FileLogging,
    /// `--quiet`.
    pub quiet: bool,
    /// Whether a real terminal is behind this process. False for a detached child (no stdout
    /// worth writing to) even though it otherwise runs like a foreground `Run`.
    pub terminal: bool,
}

/// Keeps `tracing-appender`'s background writer thread alive. Must be held for the process's
/// lifetime (bound in `main`, never dropped early) or buffered lines are lost on exit.
pub struct Guard(#[allow(dead_code)] Option<tracing_appender::non_blocking::WorkerGuard>);

/// The subscriber the layers attach to: a `Registry` already wrapped with the `EnvFilter`, so
/// the filter runs once for the whole stack rather than once per layer.
type Filtered = tracing_subscriber::layer::Layered<EnvFilter, Registry>;
type BoxedLayer = Box<dyn Layer<Filtered> + Send + Sync>;

/// A `FormatFields` that prints only an event's `context` and `message` fields, as `[context]
/// message`, dropping every other structured field (`path`, `error`, `retry_in_secs`, ...).
/// Used for `Verbosity::Terse` text output.
///
/// `tracing_subscriber`'s default `FormatEvent` writes the timestamp and level (and, with
/// `with_target(false)`, skips the module-path target), then delegates everything after that to
/// a `FormatFields` implementation -- this is that implementation. A full custom `FormatEvent`
/// isn't needed since the built-in preamble is already what Terse wants; only the field
/// rendering needs to change. The crate has no "message only" switch on the stock formatter
/// (hiding fields also hides the message, since the message is itself recorded as a field named
/// `"message"`), so this picks `context` and `message` out by name and discards the rest.
struct TerseFields;

impl<'writer> fmt::format::FormatFields<'writer> for TerseFields {
    fn format_fields<R: tracing_subscriber::field::RecordFields>(
        &self,
        mut writer: fmt::format::Writer<'writer>,
        fields: R,
    ) -> std::fmt::Result {
        #[derive(Default)]
        struct Extract {
            context: Option<String>,
            message: Option<String>,
        }
        impl tracing::field::Visit for Extract {
            fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
                if field.name() == "context" {
                    self.context = Some(value.to_string());
                }
            }
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                match field.name() {
                    // The message comes from the macro's format string, recorded via
                    // `fmt::Arguments`, whose `Debug` impl already matches its `Display` --
                    // that's also how tracing-subscriber's own default formatter reads it.
                    "message" => self.message = Some(format!("{value:?}")),
                    // Fallback: `context` is always passed as a `&str` at this codebase's call
                    // sites (see the module doc comment), so `record_str` normally handles it.
                    "context" if self.context.is_none() => {
                        self.context = Some(format!("{value:?}"));
                    }
                    _ => {}
                }
            }
        }
        let mut extract = Extract::default();
        fields.record(&mut extract);
        if let Some(context) = extract.context {
            write!(writer, "[{context}] ")?;
        }
        write!(writer, "{}", extract.message.unwrap_or_default())
    }
}

fn fmt_layer<W>(format: LogFormat, verbosity: Verbosity, writer: W) -> BoxedLayer
where
    W: for<'w> fmt::MakeWriter<'w> + Send + Sync + 'static,
{
    match format {
        LogFormat::Text => match verbosity {
            Verbosity::Terse => fmt::layer()
                .with_writer(writer)
                .with_target(false)
                .fmt_fields(TerseFields)
                .boxed(),
            Verbosity::Verbose => fmt::layer().with_writer(writer).with_target(false).boxed(),
        },
        // Always full fields, regardless of verbosity -- see `Verbosity`'s doc comment.
        LogFormat::Json => fmt::layer().json().with_writer(writer).boxed(),
    }
}

/// The directory logs are written to by default. Linux: `$XDG_STATE_HOME/markdown-leaflet/logs`
/// (falling back to `~/.local/state/...`), via `dirs::state_dir()`. macOS and Windows have no
/// state-dir equivalent in the `dirs` crate, so their platform conventions are built by hand.
/// Mirrors `Config::path()`'s `cfg(test)` guard: tests never touch (or depend on the timing of)
/// a real log directory.
pub fn log_dir() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join("mdp-test-logs");
    }
    platform_log_dir().unwrap_or_else(|| std::env::temp_dir().join("markdown-leaflet/logs"))
}

#[cfg(target_os = "linux")]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::state_dir().map(|dir| dir.join("markdown-leaflet/logs"))
}

#[cfg(target_os = "macos")]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|dir| dir.join("Library/Logs/Markdown Leaflet"))
}

#[cfg(target_os = "windows")]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join("Markdown Leaflet/Logs"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn platform_log_dir() -> Option<PathBuf> {
    None
}

/// The filter used when neither `--log-level` nor `RUST_LOG` says otherwise. `iced_winit` logs a
/// full `Debug` dump of `WindowAttributes` via the `log` crate at `info` on window creation,
/// which includes the embedded window icon's raw RGBA bytes (a million-plus numbers); `log`
/// records reach this filter as `tracing` events (via `tracing_log::LogTracer`, installed by
/// `try_init` below) targeted at the logging crate's own module path -- `iced_winit`, not
/// `winit`. Quieting that target to `warn` here keeps the default log readable without touching
/// `--log-level`/`RUST_LOG`, which stay verbatim (issue #129).
const DEFAULT_FILTER: &str = "info,iced_winit=warn";

fn build_filter(cli_level: Option<&str>) -> EnvFilter {
    if let Some(level) = cli_level {
        // A bad CLI level is rejected at parse time (`domain::cli::parse`), so this directive
        // is always one of tracing's five level names and never fails to parse.
        return EnvFilter::try_new(level).unwrap_or_else(|_| EnvFilter::new("info"));
    }
    EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER))
}

/// A non-blocking file writer over `dir`, rotating daily with a retained-file cap, plus an
/// age-based prune pass over anything older than the retention window. Returns an error rather
/// than panicking on a directory/file that can't be created — the caller falls back to
/// stdout-only logging (issue #83 §3.1, §4.1: a logging failure must not crash the app).
fn rolling_file_writer(
    dir: &std::path::Path,
) -> std::io::Result<(
    tracing_appender::non_blocking::NonBlocking,
    tracing_appender::non_blocking::WorkerGuard,
)> {
    std::fs::create_dir_all(dir)?;
    rotation::prune(dir, std::time::SystemTime::now(), rotation::RETENTION);
    let writer = rotation::SizeRotatingWriter::new(dir.to_path_buf(), rotation::MAX_FILE_BYTES);
    Ok(tracing_appender::non_blocking(writer))
}

/// An explicit `--log-file` writer: the exact file the user named, no rotation (they asked for
/// this one file).
fn fixed_file_writer(
    path: &std::path::Path,
) -> std::io::Result<(
    tracing_appender::non_blocking::NonBlocking,
    tracing_appender::non_blocking::WorkerGuard,
)> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    Ok(tracing_appender::non_blocking(file))
}

/// Installs the process's one `tracing` subscriber. Idempotent in the sense the issue asks for
/// ("one subscriber installed per process"): `main` calls this exactly once, before any other
/// module logs. Never panics — a failed file open falls back to stdout-only with one `eprintln!`
/// warning, and a subscriber already installed (e.g. a test harness that initialized one) is
/// reported the same way rather than aborting the process.
pub fn init(options: &Options) -> Guard {
    let mut layers: Vec<BoxedLayer> = Vec::new();

    if options.terminal && !options.quiet {
        layers.push(fmt_layer(
            options.format,
            options.verbosity,
            std::io::stdout,
        ));
    }

    let mut guard = None;
    let opened = match &options.file_logging {
        FileLogging::Default => Some(rolling_file_writer(&log_dir())),
        FileLogging::Explicit(path) => Some(fixed_file_writer(path)),
        FileLogging::Disabled => None,
    };
    if let Some(opened) = opened {
        match opened {
            Ok((writer, worker_guard)) => {
                guard = Some(worker_guard);
                layers.push(fmt_layer(options.format, options.verbosity, writer));
            }
            Err(error) => {
                eprintln!(
                    "markdown-leaflet: could not open the log file ({error}); continuing with terminal logging only"
                );
            }
        }
    }

    let filter = build_filter(options.cli_level.as_deref());
    let subscriber = tracing_subscriber::registry().with(filter).with(layers);
    if let Err(error) = subscriber.try_init() {
        eprintln!("markdown-leaflet: logging already initialized ({error}); continuing");
    }

    Guard(guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_dir_under_test_never_touches_a_real_directory() {
        let dir = log_dir();
        assert!(dir.starts_with(std::env::temp_dir()));
        assert!(dir.to_string_lossy().contains("mdp-test-logs"));
    }

    #[test]
    fn an_unparseable_filter_string_falls_back_to_info_instead_of_panicking() {
        // `EnvFilter`'s directive grammar treats most strings as a bare module-path target
        // (accepting almost anything), so only a string with a genuinely malformed level after
        // `=` is rejected. `build_filter` must still return something usable, never panic.
        let filter = build_filter(Some("app=not-a-level"));
        assert_eq!(filter.to_string(), "info");
    }

    #[test]
    fn default_filter_quiets_iced_winits_window_attributes_dump() {
        // Only meaningful without `RUST_LOG` set; skip rather than touch process-wide env state
        // other tests might rely on.
        if std::env::var("RUST_LOG").is_ok() {
            return;
        }
        // `EnvFilter::to_string` doesn't preserve directive order, so compare the parsed
        // directives rather than the literal string.
        let filter = build_filter(None).to_string();
        assert!(filter.contains("iced_winit=warn"), "{filter}");
        assert!(filter.contains("info"), "{filter}");
    }

    #[test]
    fn an_explicit_level_is_used_verbatim() {
        let filter = build_filter(Some("debug"));
        assert_eq!(filter.to_string(), "debug");
    }

    #[test]
    fn verbosity_names_round_trip() {
        for verbosity in Verbosity::ALL {
            assert_eq!(Verbosity::from_name(verbosity.as_str()), Some(verbosity));
        }
        assert_eq!(Verbosity::from_name("silly"), None);
        assert!(Verbosity::names().contains("terse"));
        assert!(Verbosity::names().contains("verbose"));
    }

    #[test]
    fn verbosity_defaults_to_terse() {
        assert_eq!(Verbosity::default(), Verbosity::Terse);
    }

    /// An in-memory writer, `Clone`d by `tracing-subscriber` once per event via `MakeWriter`,
    /// that all share one buffer -- the usual pattern for capturing formatted output in a test
    /// without touching stdout or a real file.
    #[derive(Clone, Default)]
    struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Captured {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            self.0.lock().unwrap().flush()
        }
    }

    impl<'w> fmt::MakeWriter<'w> for Captured {
        type Writer = Self;
        fn make_writer(&'w self) -> Self::Writer {
            self.clone()
        }
    }

    /// Strips the ANSI color/style escapes the default formatter writes for a terminal, so
    /// substring assertions on the captured text aren't broken up by an escape sequence sitting
    /// between two characters that otherwise read together (e.g. `path` and `=`).
    fn strip_ansi(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\u{1b}' {
                for c in chars.by_ref() {
                    if c == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn captured_text(verbosity: Verbosity) -> String {
        let captured = Captured::default();
        let layer = fmt_layer(LogFormat::Text, verbosity, captured.clone());
        let subscriber = tracing_subscriber::registry()
            .with(build_filter(Some("trace")))
            .with(layer);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(context = "fs", path = "README.md", "opened file");
        });
        strip_ansi(&String::from_utf8(captured.0.lock().unwrap().clone()).unwrap())
    }

    #[test]
    fn terse_text_shows_context_and_message_but_no_field_dump() {
        let line = captured_text(Verbosity::Terse);
        assert!(line.contains("[fs]"), "{line}");
        assert!(line.contains("opened file"), "{line}");
        assert!(!line.contains("path="), "{line}");
        assert!(!line.contains("README.md"), "{line}");
    }

    #[test]
    fn verbose_text_includes_the_full_field_dump() {
        let line = captured_text(Verbosity::Verbose);
        assert!(line.contains("opened file"), "{line}");
        assert!(line.contains("path="), "{line}");
        assert!(line.contains("README.md"), "{line}");
    }
}
