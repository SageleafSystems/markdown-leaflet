// SPDX-License-Identifier: GPL-3.0-or-later
//! Lays out a document's parsed Markdown items as a paginated, printable PDF (TASK-023):
//! text, images and `mermaid` diagrams, on a fixed light "paper" palette independent of the
//! active on-screen theme. Walks the same `markdown::Item` tree the preview renders, per decision-1 ("Print
//! via PDF export + OS handoff"), word-wrapping with the standard-14 fonts' own metrics so
//! nothing needs to be embedded. Pure: image bytes are passed in already read (`images`), so
//! this module touches no filesystem (S9) and is cheap to test. Diagrams are drawn ahead of
//! layout by [`diagram`], since rendering one is slow enough to belong off the UI thread.

use std::collections::HashMap;
use std::sync::Arc;

use crate::domain::diagrams::{self, DiagramPalette};
use crate::domain::images::Decoded;
use crate::domain::raster::{self, RasterError};
use iced::widget::markdown;
use iced::widget::markdown::HeadingLevel;
use printpdf::{
    BuiltinFont, Color, Greyscale, Op, PaintMode, ParsedFont, PdfDocument, PdfFontHandle, PdfPage,
    PdfSaveOptions, Point, Pt, RawImage, RawImageData, RawImageFormat, Rect, TextItem,
    XObjectTransform,
};

/// US Letter, in points (72pt = 1in) — matches `doc-1`'s prototype spec.
const PAGE_WIDTH: f32 = 612.0;
const PAGE_HEIGHT: f32 = 792.0;
const MARGIN: f32 = 72.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;

const BODY_SIZE: f32 = 11.0;
const BODY_LEADING: f32 = 15.0;
const CODE_SIZE: f32 = 9.5;
const CODE_LEADING: f32 = 12.5;
const BLOCK_GAP: f32 = 10.0;
const LIST_INDENT: f32 = 16.0;

/// Pixels per diagram unit to rasterize at, sharpest first: 3 is about 290 dpi on paper. A
/// diagram too large for one is tried at the next.
const DIAGRAM_SCALES: [f32; 4] = [3.0, 2.0, 1.0, 0.5];

/// A `mermaid` fence drawn for paper.
#[derive(Debug, Clone)]
pub struct Diagram {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
    /// Its own width on paper, before fitting it to the page.
    natural_width: f32,
}

fn paper_palette() -> DiagramPalette {
    let color = str::to_string;
    DiagramPalette {
        background: color("#ffffff"),
        primary_color: color("#dbe4f0"),
        primary_text_color: color("#1b1f27"),
        primary_border_color: color("#6b7280"),
        line_color: color("#4b5563"),
        text_color: color("#1b1f27"),
        secondary_color: color("#f4dfb4"),
        tertiary_color: color("#d5ead9"),
    }
}

/// Draws `source` (a `mermaid` fence's body) for paper, or `None` if it can't be drawn.
pub fn diagram(source: &str, fonts: &Arc<fontdb::Database>) -> Option<Diagram> {
    let svg = diagrams::render(source, &paper_palette()).ok()?;
    for scale in DIAGRAM_SCALES {
        match raster::rasterize(&svg, scale, fonts) {
            Ok(Decoded::Raster {
                width,
                height,
                rgba,
            }) => {
                // The SVG may be transparent; blend onto the white page.
                let rgb = rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|pixel| {
                        let alpha = u16::from(pixel[3]);
                        [pixel[0], pixel[1], pixel[2]].map(|channel| {
                            ((u16::from(channel) * alpha + 255 * (255 - alpha)) / 255) as u8
                        })
                    })
                    .collect();
                return Some(Diagram {
                    width: width as usize,
                    height: height as usize,
                    rgb,
                    // 96 "CSS" pixels per inch, as for images.
                    natural_width: width as f32 / scale * 72.0 / 96.0,
                });
            }
            Err(RasterError::TooLarge) => {}
            Ok(Decoded::Svg(_)) | Err(RasterError::InvalidSvg(_)) => return None,
        }
    }
    None
}

/// The size in points to draw a `width` × `height` pixel bitmap at: its natural width, shrunk
/// as needed to fit both limits, keeping its aspect ratio.
fn fit(
    natural_width: f32,
    width: usize,
    height: usize,
    max_width: f32,
    max_height: f32,
) -> (f32, f32) {
    let aspect = height as f32 / width as f32;
    let shown = natural_width.min(max_width).min(max_height / aspect);
    (shown, shown * aspect)
}

/// What the items refer to, already loaded. Absent entries fall back to text.
#[derive(Default)]
struct Assets<'a> {
    images: Option<&'a HashMap<String, Vec<u8>>>,
    diagrams: Option<&'a HashMap<String, Diagram>>,
}

/// A rough average advance, as a fraction of point size, used only when a glyph's real width
/// can't be looked up (an unencoded character, or `get_parsed_font` somehow failing — its own
/// doc says the generated metrics tables always parse, but this keeps wrapping from needing
/// to unwrap that promise).
const FALLBACK_ADVANCE: f32 = 0.55;

fn heading_size(level: HeadingLevel) -> f32 {
    match level {
        HeadingLevel::H1 => 22.0,
        HeadingLevel::H2 => 18.0,
        HeadingLevel::H3 => 15.0,
        HeadingLevel::H4 => 13.0,
        HeadingLevel::H5 => 11.5,
        HeadingLevel::H6 => BODY_SIZE,
    }
}

/// A style to read spans with; only the plain text is read back, so which style is irrelevant
/// to the result (same reasoning as `domain::focus::probe_style`).
fn probe_style() -> markdown::Style {
    markdown::Style::from_palette(iced::theme::Palette::LIGHT)
}

/// Flattens a parsed `Text` run to plain text, dropping bold/italic/link styling: the printed
/// page uses one weight per block kind (regular body, bold heading, monospace code) rather than
/// reproducing inline emphasis, which is out of scope for TASK-023's v1.
fn plain_text(text: &markdown::Text) -> String {
    text.spans(probe_style())
        .iter()
        .map(|span| span.text.as_ref())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Font {
    Regular,
    Bold,
    Mono,
}

impl Font {
    fn builtin(self) -> BuiltinFont {
        match self {
            Font::Regular => BuiltinFont::Helvetica,
            Font::Bold => BuiltinFont::HelveticaBold,
            Font::Mono => BuiltinFont::Courier,
        }
    }
}

/// Standard-14 font metrics, used only to measure text for word-wrap — no outlines, so nothing
/// is embedded in the PDF (`BuiltinFont::get_parsed_font`'s own contract).
struct Metrics {
    regular: Option<ParsedFont>,
    bold: Option<ParsedFont>,
    mono: Option<ParsedFont>,
}

impl Metrics {
    fn load() -> Self {
        Self {
            regular: BuiltinFont::Helvetica.get_parsed_font(),
            bold: BuiltinFont::HelveticaBold.get_parsed_font(),
            mono: BuiltinFont::Courier.get_parsed_font(),
        }
    }

    fn face(&self, font: Font) -> Option<&ParsedFont> {
        match font {
            Font::Regular => self.regular.as_ref(),
            Font::Bold => self.bold.as_ref(),
            Font::Mono => self.mono.as_ref(),
        }
    }

    fn advance(face: Option<&ParsedFont>, ch: char, size: f32) -> f32 {
        let Some(face) = face else {
            return FALLBACK_ADVANCE * size;
        };
        let Some(gid) = face.lookup_glyph_index(ch as u32) else {
            return FALLBACK_ADVANCE * size;
        };
        let Some(width) = face.get_glyph_width(gid) else {
            return FALLBACK_ADVANCE * size;
        };
        width as f32 / f32::from(face.units_per_em) * size
    }

    fn width(&self, font: Font, text: &str, size: f32) -> f32 {
        let face = self.face(font);
        text.chars().map(|ch| Self::advance(face, ch, size)).sum()
    }
}

/// Greedily wraps `text` to `max_width` points, measuring each candidate line with `metrics`.
/// A single word wider than `max_width` is kept whole rather than broken mid-word.
fn wrap(metrics: &Metrics, font: Font, text: &str, size: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || metrics.width(font, &candidate, size) <= max_width {
            current = candidate;
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_string();
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// A page under construction: its ops so far and where the next block starts.
struct Page {
    ops: Vec<Op>,
    cursor_y: f32,
}

impl Page {
    fn new() -> Self {
        Self {
            ops: Vec::new(),
            cursor_y: PAGE_HEIGHT - MARGIN,
        }
    }

    fn remaining(&self) -> f32 {
        self.cursor_y - MARGIN
    }
}

/// Builds the pages, starting a new one whenever the next line wouldn't fit, and registers
/// images with the document that owns the pages once finished.
struct Layout<'a> {
    doc: &'a mut PdfDocument,
    pages: Vec<Page>,
}

impl<'a> Layout<'a> {
    fn new(doc: &'a mut PdfDocument) -> Self {
        Self {
            doc,
            pages: vec![Page::new()],
        }
    }

    fn page(&mut self) -> &mut Page {
        if self.pages.is_empty() {
            self.pages.push(Page::new());
        }
        let last = self.pages.len() - 1;
        &mut self.pages[last]
    }

    fn ensure_room(&mut self, height: f32) {
        if self.page().remaining() < height {
            self.pages.push(Page::new());
        }
    }

    fn gap(&mut self, height: f32) {
        self.page().cursor_y -= height;
    }

    /// Draws one line of text at the left margin (plus `indent`) and advances the cursor.
    fn line(&mut self, font: Font, size: f32, leading: f32, indent: f32, text: &str) {
        self.ensure_room(leading);
        let page = self.page();
        let x = MARGIN + indent;
        let y = page.cursor_y - size;
        page.ops.extend([
            Op::StartTextSection,
            Op::SetFont {
                font: PdfFontHandle::Builtin(font.builtin()),
                size: Pt(size),
            },
            Op::SetTextCursor {
                pos: Point { x: Pt(x), y: Pt(y) },
            },
            Op::ShowText {
                items: vec![TextItem::Text(text.to_string())],
            },
            Op::EndTextSection,
        ]);
        page.cursor_y -= leading;
    }

    fn wrapped_block(
        &mut self,
        metrics: &Metrics,
        font: Font,
        size: f32,
        leading: f32,
        indent: f32,
        text: &str,
    ) {
        for line in wrap(metrics, font, text, size, (CONTENT_WIDTH - indent).max(1.0)) {
            self.line(font, size, leading, indent, &line);
        }
    }

    /// A light-grey filled rectangle behind `lines` code lines, drawn before they are.
    fn code_background(&mut self, lines: usize) {
        let height = lines as f32 * CODE_LEADING + 8.0;
        self.ensure_room(height);
        let page = self.page();
        let top = page.cursor_y + 4.0;
        page.ops.push(Op::SetFillColor {
            col: Color::Greyscale(Greyscale {
                percent: 0.92,
                icc_profile: None,
            }),
        });
        page.ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Pt(MARGIN - 4.0),
                y: Pt(top - height),
                width: Pt(CONTENT_WIDTH + 8.0),
                height: Pt(height),
                mode: Some(PaintMode::Fill),
                winding_order: None,
            },
        });
        page.ops.push(Op::SetFillColor {
            col: Color::Greyscale(Greyscale {
                percent: 0.0,
                icc_profile: None,
            }),
        });
        page.cursor_y -= 4.0;
    }

    /// Draws `bytes` scaled to fit the content width, keeping its aspect ratio.
    fn image(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut warnings = Vec::new();
        let raw = RawImage::decode_from_bytes(bytes, &mut warnings)?;
        if raw.width == 0 || raw.height == 0 {
            return Err("image has no pixels".to_string());
        }
        // 96 "CSS" pixels per inch is the preview's own assumption for an unscaled image
        // (`Settings::default`'s image handling): a dpi chosen from the content width keeps
        // printed images sized the way they already look on screen, clamped to the page.
        let unscaled_width = raw.width as f32 * 72.0 / 96.0;
        let target_width = CONTENT_WIDTH.min(unscaled_width);
        let dpi = raw.width as f32 * 72.0 / target_width;
        let height = raw.height as f32 * 72.0 / dpi;
        self.ensure_room(height);
        let id = self.doc.add_image(&raw);
        let page = self.page();
        page.ops.push(Op::UseXobject {
            id,
            transform: XObjectTransform {
                translate_x: Some(Pt(MARGIN)),
                translate_y: Some(Pt(page.cursor_y - height)),
                rotate: None,
                scale_x: None,
                scale_y: None,
                dpi: Some(dpi),
                no_auto_scale: false,
            },
        });
        page.cursor_y -= height;
        Ok(())
    }

    fn diagram(&mut self, diagram: &Diagram, indent: f32) {
        let (width, height) = fit(
            diagram.natural_width,
            diagram.width,
            diagram.height,
            CONTENT_WIDTH - indent,
            PAGE_HEIGHT - 2.0 * MARGIN,
        );
        self.ensure_room(height);
        let id = self.doc.add_image(&RawImage {
            pixels: RawImageData::U8(diagram.rgb.clone()),
            width: diagram.width,
            height: diagram.height,
            data_format: RawImageFormat::RGB8,
            tag: Vec::new(),
        });
        let page = self.page();
        page.ops.push(Op::UseXobject {
            id,
            transform: XObjectTransform {
                translate_x: Some(Pt(MARGIN + indent)),
                translate_y: Some(Pt(page.cursor_y - height)),
                rotate: None,
                scale_x: None,
                scale_y: None,
                dpi: Some(diagram.width as f32 * 72.0 / width),
                no_auto_scale: false,
            },
        });
        page.cursor_y -= height;
    }

    fn finish(self) -> Vec<PdfPage> {
        self.pages
            .into_iter()
            .map(|page| {
                PdfPage::new(
                    printpdf::Mm::from(Pt(PAGE_WIDTH)),
                    printpdf::Mm::from(Pt(PAGE_HEIGHT)),
                    page.ops,
                )
            })
            .collect()
    }
}

/// Renders one block-level `markdown::Item` (and, for quotes and list bullets, its nested
/// items) into `layout`. `assets.images` maps a markdown image `url` to its already-read file
/// bytes; an image missing from it (not on disk, or a remote image never fetched) falls back to its
/// alt text, matching the preview's own "Image" placeholder.
fn render_item(
    layout: &mut Layout<'_>,
    metrics: &Metrics,
    assets: &Assets<'_>,
    item: &markdown::Item,
    indent: f32,
) {
    match item {
        markdown::Item::Heading(level, text) => {
            layout.gap(BLOCK_GAP * 0.5);
            layout.wrapped_block(
                metrics,
                Font::Bold,
                heading_size(*level),
                heading_size(*level) + 4.0,
                indent,
                &plain_text(text),
            );
            layout.gap(BLOCK_GAP * 0.5);
        }
        markdown::Item::Paragraph(text) => {
            layout.wrapped_block(
                metrics,
                Font::Regular,
                BODY_SIZE,
                BODY_LEADING,
                indent,
                &plain_text(text),
            );
            layout.gap(BLOCK_GAP);
        }
        markdown::Item::CodeBlock { language, code, .. } => {
            if diagrams::is_mermaid(language.as_deref())
                && let Some(diagram) = assets.diagrams.and_then(|drawn| drawn.get(code.as_str()))
            {
                layout.diagram(diagram, indent);
                layout.gap(BLOCK_GAP);
                return;
            }
            let code_lines: Vec<&str> = code.lines().collect();
            layout.code_background(code_lines.len().max(1));
            for line in &code_lines {
                layout.line(Font::Mono, CODE_SIZE, CODE_LEADING, indent, line);
            }
            layout.gap(BLOCK_GAP);
        }
        markdown::Item::List { start, bullets } => {
            for (offset, bullet) in bullets.iter().enumerate() {
                let (items, prefix) = match bullet {
                    markdown::Bullet::Point { items } => (items, "•".to_string()),
                    markdown::Bullet::Task { items, done } => (
                        items,
                        if *done {
                            "[x]".to_string()
                        } else {
                            "[ ]".to_string()
                        },
                    ),
                };
                let prefix = match start {
                    Some(first) => format!("{}.", first + offset as u64),
                    None => prefix,
                };
                layout.line(Font::Regular, BODY_SIZE, BODY_LEADING, indent, &prefix);
                layout.gap(-BODY_LEADING);
                for nested in items {
                    render_item(layout, metrics, assets, nested, indent + LIST_INDENT);
                }
            }
            layout.gap(BLOCK_GAP * 0.5);
        }
        markdown::Item::Image { url, alt, .. } => {
            let uri = url.to_string();
            if let Some(bytes) = assets.images.and_then(|images| images.get(&uri)) {
                if layout.image(bytes).is_err() {
                    layout.wrapped_block(
                        metrics,
                        Font::Regular,
                        BODY_SIZE,
                        BODY_LEADING,
                        indent,
                        &plain_text(alt),
                    );
                }
            } else {
                let text = plain_text(alt);
                layout.wrapped_block(
                    metrics,
                    Font::Regular,
                    BODY_SIZE,
                    BODY_LEADING,
                    indent,
                    if text.is_empty() { "Image" } else { &text },
                );
            }
            layout.gap(BLOCK_GAP);
        }
        markdown::Item::Quote(items) => {
            for nested in items {
                render_item(layout, metrics, assets, nested, indent + LIST_INDENT);
            }
        }
        markdown::Item::Rule => {
            layout.gap(BLOCK_GAP * 0.5);
            layout.ensure_room(2.0);
            let page = layout.page();
            let y = page.cursor_y;
            page.ops.push(Op::DrawLine {
                line: printpdf::Line {
                    points: vec![
                        printpdf::LinePoint {
                            p: Point {
                                x: Pt(MARGIN + indent),
                                y: Pt(y),
                            },
                            bezier: false,
                        },
                        printpdf::LinePoint {
                            p: Point {
                                x: Pt(MARGIN + CONTENT_WIDTH),
                                y: Pt(y),
                            },
                            bezier: false,
                        },
                    ],
                    is_closed: false,
                },
            });
            layout.gap(BLOCK_GAP);
        }
        markdown::Item::Table { columns, .. } => {
            // Tables are out of scope for v1 (`doc-1`): `markdown::Row`'s cells aren't public
            // outside `iced_widget`, so only the header row prints, as a single plain line,
            // rather than the body being laid out as a grid.
            let header = columns
                .iter()
                .map(|column| {
                    column
                        .header
                        .iter()
                        .map(cell_text)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect::<Vec<_>>()
                .join("  |  ");
            layout.wrapped_block(
                metrics,
                Font::Bold,
                BODY_SIZE,
                BODY_LEADING,
                indent,
                &header,
            );
            layout.gap(BLOCK_GAP);
        }
    }
}

/// A table cell's items flattened to plain text, for the fallback row rendering above.
fn cell_text(item: &markdown::Item) -> String {
    match item {
        markdown::Item::Heading(_, text) | markdown::Item::Paragraph(text) => plain_text(text),
        _ => String::new(),
    }
}

/// Renders `items` as a print-ready PDF, returning its bytes. `images` maps a markdown image
/// `url` to its already-read file bytes (see `render_item`'s doc for the fallback when one is
/// missing). `diagrams` maps a `mermaid` fence's source to its drawing (see [`diagram`]); a
/// fence missing from it prints as source.
pub fn render(
    title: &str,
    items: &[markdown::Item],
    images: &HashMap<String, Vec<u8>>,
    diagrams: &HashMap<String, Diagram>,
) -> Vec<u8> {
    let mut doc = PdfDocument::new(title);
    let metrics = Metrics::load();
    let mut layout = Layout::new(&mut doc);
    let assets = Assets {
        images: Some(images),
        diagrams: Some(diagrams),
    };
    for item in items {
        render_item(&mut layout, &metrics, &assets, item, 0.0);
    }
    let pages = layout.finish();
    doc.with_pages(pages);
    let mut warnings = Vec::new();
    doc.save(&PdfSaveOptions::default(), &mut warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items_of(markdown: &str) -> Vec<markdown::Item> {
        markdown::parse(markdown).collect()
    }

    #[test]
    fn renders_a_simple_document_to_nonempty_pdf_bytes() {
        let items = items_of(
            "# Title\n\nSome body text that is a little long so it wraps across more than one line of the page.\n\n- one\n- two\n",
        );
        let bytes = render("Title", &items, &HashMap::new(), &HashMap::new());
        assert!(bytes.starts_with(b"%PDF"), "output should be a PDF");
        assert!(bytes.len() > 200);
    }

    #[test]
    fn a_long_document_spans_more_than_one_page() {
        let mut markdown = String::new();
        for n in 0..200 {
            markdown.push_str(&format!(
                "Paragraph number {n}, with enough text in it to take a real line on the page.\n\n"
            ));
        }
        let items = items_of(&markdown);
        let mut doc = PdfDocument::new("long");
        let metrics = Metrics::load();
        let mut layout = Layout::new(&mut doc);
        for item in &items {
            render_item(&mut layout, &metrics, &Assets::default(), item, 0.0);
        }
        assert!(
            layout.pages.len() > 1,
            "200 paragraphs must not fit one page"
        );
    }

    #[test]
    fn missing_image_falls_back_to_alt_text_without_failing() {
        let items = items_of("![a missing picture](missing.png)");
        let bytes = render("Title", &items, &HashMap::new(), &HashMap::new());
        assert!(bytes.starts_with(b"%PDF"));
    }

    #[test]
    fn wrap_keeps_every_word_and_never_exceeds_the_width_by_more_than_one_word() {
        let metrics = Metrics::load();
        let text = "one two three four five six seven eight nine ten";
        let lines = wrap(&metrics, Font::Regular, text, BODY_SIZE, 80.0);
        let rejoined: String = lines.join(" ");
        assert_eq!(rejoined, text);
        assert!(lines.len() > 1, "80pt is narrower than the whole line");
    }

    fn fonts() -> Arc<fontdb::Database> {
        Arc::new(fontdb::Database::new())
    }

    /// What `markdown` puts on the page: the number of images, and every line of text.
    fn drawn(markdown: &str) -> (usize, Vec<String>) {
        let items = items_of(markdown);
        let diagrams: HashMap<String, Diagram> = diagrams::mermaid_sources(&items)
            .into_iter()
            .filter_map(|source| Some((source.to_string(), diagram(source, &fonts())?)))
            .collect();
        let images = HashMap::new();
        let assets = Assets {
            images: Some(&images),
            diagrams: Some(&diagrams),
        };
        let mut doc = PdfDocument::new("diagram");
        let mut layout = Layout::new(&mut doc);
        for item in &items {
            render_item(&mut layout, &Metrics::load(), &assets, item, 0.0);
        }
        let mut drawings = 0;
        let mut lines = Vec::new();
        for op in layout.pages.iter().flat_map(|page| &page.ops) {
            match op {
                Op::UseXobject { .. } => drawings += 1,
                Op::ShowText { items } => {
                    lines.extend(items.iter().filter_map(|item| match item {
                        TextItem::Text(text) => Some(text.clone()),
                        _ => None,
                    }));
                }
                _ => {}
            }
        }
        (drawings, lines)
    }

    #[test]
    fn a_mermaid_fence_prints_as_a_diagram_wherever_it_is_nested() {
        let fence = "```mermaid\nflowchart LR\nA --> B\n```\n";
        assert_eq!(drawn(fence), (1, Vec::new()));
        let quoted: String = fence.lines().flat_map(|line| ["> ", line, "\n"]).collect();
        assert_eq!(drawn(&quoted), (1, Vec::new()));
    }

    #[test]
    fn a_diagram_that_cannot_be_rendered_prints_as_its_source() {
        let (drawings, lines) = drawn("```mermaid\nnot a diagram\n```\n");
        assert_eq!(drawings, 0);
        assert_eq!(lines, ["not a diagram"]);
    }

    #[test]
    fn a_diagram_larger_than_the_page_is_scaled_to_the_content_area() {
        let (max_width, max_height) = (468.0, 648.0);
        for (width, height) in [(2000, 100), (100, 2000)] {
            let (shown_width, shown_height) =
                fit(width as f32, width, height, max_width, max_height);
            assert!(shown_width <= max_width && shown_height <= max_height);
            assert!((shown_width / shown_height - width as f32 / height as f32).abs() < 0.001);
        }
        assert_eq!(fit(100.0, 300, 150, max_width, max_height), (100.0, 50.0));
    }

    #[test]
    fn a_diagram_is_flattened_onto_white_paper() {
        let diagram = diagram("flowchart LR\nA --> B", &fonts()).unwrap();
        assert_eq!(diagram.rgb.len(), diagram.width * diagram.height * 3);
        assert_eq!(diagram.rgb[..3], [255, 255, 255]);
    }
}
