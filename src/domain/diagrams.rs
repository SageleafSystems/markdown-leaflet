// SPDX-License-Identifier: GPL-3.0-or-later
//! Rendering a `mermaid` fence's source to SVG. The only module that knows about `merman`;
//! `domain::raster` turns the SVG this produces into a bitmap, off the UI thread, without ever
//! involving this module or `merman` again.

use iced::widget::markdown;
use merman::Renderer;
use merman::model::MermaidConfig;

/// Source text longer than this is refused before it reaches the engine: a diagram in a document
/// is prose, not a payload, and a huge fence is either a mistake or an attempt to make rendering
/// expensive.
pub const MAX_SOURCE_BYTES: usize = 64 * 1024;

/// Every `mermaid` fenced code block's source in `items`, in document order, looking inside
/// lists and quotes the same way `domain::images::image_urls` does for images. A fence is a
/// diagram when the first word of its info string is `mermaid`, ignoring case; any other fence
/// (including one with trailing info, e.g. `mermaid foo`) is left alone.
pub fn mermaid_sources(items: &[markdown::Item]) -> Vec<&str> {
    let mut sources = Vec::new();
    collect(items, &mut sources);
    sources
}

fn collect<'a>(items: &'a [markdown::Item], sources: &mut Vec<&'a str>) {
    for item in items {
        match item {
            markdown::Item::CodeBlock { language, code, .. } if is_mermaid(language.as_deref()) => {
                sources.push(code.as_str());
            }
            markdown::Item::Quote(inner) => collect(inner, sources),
            markdown::Item::List { bullets, .. } => {
                for bullet in bullets {
                    match bullet {
                        markdown::Bullet::Point { items }
                        | markdown::Bullet::Task { items, .. } => {
                            collect(items, sources);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether a fence's info string names it a `mermaid` diagram: the first word, ignoring case.
/// `ui::find_viewer::FindViewer::code_block` uses this to decide whether a fence it is about to
/// draw is a diagram at all, before anything in this module runs.
pub(crate) fn is_mermaid(language: Option<&str>) -> bool {
    language
        .and_then(|language| language.split_whitespace().next())
        .is_some_and(|word| word.eq_ignore_ascii_case("mermaid"))
}

/// The colors a diagram renders with, derived from the active appearance (`ui::theme`) plus any
/// user colors from the config file. Every field is a CSS color string, fed straight into
/// Mermaid's own `themeVariables` under the `base` theme, which is Mermaid's documented mechanism
/// for a minimal custom palette: the handful of colors here are enough for `base` to derive every
/// other variable a diagram type needs (alternate fills, borders, labels, ...).
///
/// Deliberately carries no font information: merman's own `themeVariables.fontFamily` silently
/// drops a family name ending in a space then a single digit (confirmed against merman 0.13.1),
/// which is exactly the shape of our bundled "Source Sans 3". Font selection instead happens
/// entirely in the rasterize step, by mapping the CSS generic family keywords (`sans-serif`,
/// `monospace`, ...) merman's SVG always falls back to onto our bundled fonts — independent of
/// whatever literal family name merman happens to emit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DiagramPalette {
    pub background: String,
    pub primary_color: String,
    pub primary_text_color: String,
    pub primary_border_color: String,
    pub line_color: String,
    pub text_color: String,
    pub secondary_color: String,
    pub tertiary_color: String,
}

impl DiagramPalette {
    fn theme_config(&self) -> serde_json::Value {
        serde_json::json!({
            "theme": "base",
            "themeVariables": {
                "background": self.background,
                "primaryColor": self.primary_color,
                "primaryTextColor": self.primary_text_color,
                "primaryBorderColor": self.primary_border_color,
                "lineColor": self.line_color,
                "textColor": self.text_color,
                "secondaryColor": self.secondary_color,
                "tertiaryColor": self.tertiary_color,
            }
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DiagramError {
    #[error("the diagram source is {} (limit {})", crate::domain::document::human_size(*.0 as u64), crate::domain::document::human_size(MAX_SOURCE_BYTES as u64))]
    TooLarge(usize),
    #[error("{0}")]
    Rejected(String),
    #[error("the diagram engine crashed")]
    Panicked,
}

/// Renders `source` (a `mermaid` fence's body) to SVG text, in `palette`'s colors. The only
/// fallible, panic-catching boundary between application code and `merman`: a parse failure, an
/// unsupported or oversized diagram, and even a panic inside the engine all come back as an
/// `Err` with a short reason, never a crash.
pub fn render(source: &str, palette: &DiagramPalette) -> Result<String, DiagramError> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(DiagramError::TooLarge(source.len()));
    }
    let config = MermaidConfig::from_value(palette.theme_config());
    let renderer = Renderer::builder()
        .with_site_config(config)
        .build()
        .map_err(|error| DiagramError::Rejected(error.to_string()))?;
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| renderer.render_svg(source))) {
        Ok(Ok(output)) => Ok(output.svg().to_string()),
        Ok(Err(error)) => Err(DiagramError::Rejected(error.to_string())),
        Err(_) => Err(DiagramError::Panicked),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(primary: &str) -> DiagramPalette {
        DiagramPalette {
            background: "#1e1e2e".to_string(),
            primary_color: primary.to_string(),
            primary_text_color: "#cdd6f4".to_string(),
            primary_border_color: "#89b4fa".to_string(),
            line_color: "#89b4fa".to_string(),
            text_color: "#cdd6f4".to_string(),
            secondary_color: "#313244".to_string(),
            tertiary_color: "#45475a".to_string(),
        }
    }

    fn items(source: &str) -> Vec<markdown::Item> {
        markdown::parse(source).collect()
    }

    #[test]
    fn a_mermaid_fence_is_found_ignoring_case_and_other_fences_are_left_alone() {
        let source = "```mermaid\nflowchart LR\nA --> B\n```\n\n```rust\nfn x() {}\n```";
        assert_eq!(
            mermaid_sources(&items(source)),
            vec!["flowchart LR\nA --> B\n"]
        );

        let shouting = "```MERMAID\nflowchart LR\nA --> B\n```";
        assert_eq!(
            mermaid_sources(&items(shouting)),
            vec!["flowchart LR\nA --> B\n"]
        );
    }

    #[test]
    fn a_fence_whose_info_string_only_starts_with_mermaid_is_still_a_diagram() {
        let source = "```mermaid title=\"demo\"\nflowchart LR\nA --> B\n```";
        assert_eq!(
            mermaid_sources(&items(source)),
            vec!["flowchart LR\nA --> B\n"]
        );
    }

    #[test]
    fn a_fence_whose_info_string_merely_contains_mermaid_is_not_a_diagram() {
        let source = "```not-mermaid\nflowchart LR\nA --> B\n```";
        assert!(mermaid_sources(&items(source)).is_empty());
    }

    #[test]
    fn mermaid_fences_inside_lists_and_quotes_are_found_too() {
        let source = "- a bullet\n  ```mermaid\n  flowchart LR\n  A --> B\n  ```\n\n> a quote\n> ```mermaid\n> flowchart LR\n> C --> D\n> ```";
        let items = items(source);
        let found = mermaid_sources(&items);
        assert_eq!(found.len(), 2);
        assert!(found[0].contains("A --> B"));
        assert!(found[1].contains("C --> D"));
    }

    #[test]
    fn renders_several_diagram_types_with_their_labels() {
        let flowchart =
            render("flowchart LR\nA[Start] --> B[Finish]", &palette("#89b4fa")).unwrap();
        assert!(flowchart.contains("Start"));
        assert!(flowchart.contains("Finish"));

        let sequence = render(
            "sequenceDiagram\nAlice->>Bob: Hello\nBob-->>Alice: Hi",
            &palette("#89b4fa"),
        )
        .unwrap();
        assert!(sequence.contains("Alice"));
        assert!(sequence.contains("Bob"));

        let gantt = render(
            "gantt\ndateFormat YYYY-MM-DD\nsection A\nTask one :a1, 2026-01-01, 5d",
            &palette("#89b4fa"),
        )
        .unwrap();
        assert!(gantt.contains("Task one"));
    }

    #[test]
    fn invalid_or_unrecognised_source_is_rejected() {
        assert!(matches!(
            render("not a diagram at all, just words", &palette("#89b4fa")),
            Err(DiagramError::Rejected(_))
        ));
    }

    #[test]
    fn oversized_source_is_rejected_before_it_reaches_the_engine() {
        let huge = "flowchart LR\n".to_string() + &"A --> B\n".repeat(MAX_SOURCE_BYTES);
        assert!(matches!(
            render(&huge, &palette("#89b4fa")),
            Err(DiagramError::TooLarge(_))
        ));
    }

    #[test]
    fn a_click_directive_is_rejected_rather_than_emitted_as_a_link() {
        // `click` is Mermaid's only way to attach a callback/URL to a node. Without the
        // `parity-svg` capability (never enabled — see STORY-056.01's findings), merman refuses
        // the whole diagram rather than silently rendering a clickable `<a href>`.
        let result = render(
            "flowchart LR\nA[Start] --> B[End]\nclick A \"https://example.com\"",
            &palette("#89b4fa"),
        );
        match result {
            Err(_) => {}
            Ok(svg) => {
                assert!(!svg.contains("href=\"http"));
                assert!(!svg.contains("<a "));
            }
        }
    }

    #[test]
    fn plain_text_that_looks_like_a_url_is_only_ever_label_text() {
        let svg = render(
            "flowchart LR\nA[Visit https://example.com/x] --> B[file:///etc/passwd]",
            &palette("#89b4fa"),
        )
        .unwrap();
        assert!(!svg.contains("href=\"http"));
        assert!(!svg.contains("href=\"file"));
    }

    #[test]
    fn output_has_no_html_labels() {
        let svg = render("flowchart LR\nA[Start] --> B[End]", &palette("#89b4fa")).unwrap();
        assert!(!svg.contains("<foreignObject"));
        assert!(!svg.contains("<div"));
    }

    #[test]
    fn a_theme_block_written_in_the_diagram_source_overrides_our_default_palette() {
        let source = "%%{init: {\"theme\": \"base\", \"themeVariables\": {\"primaryColor\": \"#123456\"}}}%%\nflowchart LR\nA[Start] --> B[End]";
        let svg = render(source, &palette("#ff00ff")).unwrap();
        assert!(svg.to_lowercase().contains("123456"));
        assert!(!svg.to_lowercase().contains("ff00ff"));
    }

    #[test]
    fn output_changes_with_the_palette() {
        let a = render("flowchart LR\nA[Start] --> B[End]", &palette("#ff00ff")).unwrap();
        let b = render("flowchart LR\nA[Start] --> B[End]", &palette("#00ffff")).unwrap();
        assert_ne!(a, b);
        assert!(a.to_lowercase().contains("ff00ff"));
        assert!(b.to_lowercase().contains("00ffff"));
    }

    /// The demo document stays testable (STORY-056.08): every `mermaid` fence it shows actually
    /// renders, the same guard `domain::images`' own demo document has.
    #[test]
    fn the_demo_document_renders_every_fence_it_shows() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let demo = root.join("tests/fixtures/diagrams/demo.md");
        let text = std::fs::read_to_string(&demo).unwrap();
        let items = items(&text);
        let found = mermaid_sources(&items);
        assert_eq!(found.len(), 3, "fences: {found:?}");
        for source in found {
            render(source, &palette("#89b4fa"))
                .unwrap_or_else(|error| panic!("{source} failed to render: {error}"));
        }
    }
}
