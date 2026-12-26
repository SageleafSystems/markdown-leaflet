// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{ContextTarget, FindState, Message};
use crate::config::FontChoice;
use crate::domain::block_lines::block_lines;
use crate::domain::focus;
use crate::domain::frontmatter;
use crate::domain::paragraph::{self, Layout, Segment};
use crate::domain::selection::{BlockId, Selection};
use crate::layout::{budget, spacing, typography};
use crate::ui::context_area::ContextArea;
use crate::ui::diagrams::DiagramStore;
use crate::ui::find_viewer::FindViewer;
use crate::ui::fonts;
use crate::ui::images::{ImageMenu, ImageStore, Loaded, Slot};
use crate::ui::locate_heading::DOC_SCROLL;
use crate::ui::selectable_text::Drag;
use crate::ui::selection_area::SelectionArea;
use crate::ui::syntax;
use crate::ui::theme;
use crate::ui::theme::Appearance;
use iced::advanced::text::LineHeight;
use iced::widget::{
    Column, button, column, container, image, markdown, mouse_area, row, scrollable, svg, text,
};
use iced::{ContentFit, Element, Fill, Length, Padding};

/// Space between the window or a gutter card and the preview's text, in pixels.
pub(crate) const PREVIEW_INSET: f32 = budget::TEXT_INSET;

/// How the preview's text is set: the column width it breaks at and the body font.
#[derive(Clone, Copy)]
pub(crate) struct TextSetting {
    pub measure: f32,
    pub font: FontChoice,
    /// Extra space kept at the text's right edge for something drawn over the scrollable,
    /// such as the minimap.
    pub reserve_right: f32,
    /// Multiplies every text size in the preview (issue #76): 1.0 is the base 16px.
    pub zoom: f32,
    /// The Tab-focused heading, image, or link (issues #116, #118), if any — an entry of
    /// `State::focus_targets`, by way of `State::focused`.
    pub focused: Option<focus::Target>,
    /// Show the frontmatter block above the body (STORY-055).
    pub frontmatter: bool,
    /// Show each block's starting source line beside it (STORY-049).
    pub line_numbers: bool,
}

pub(crate) fn render_markdown<'a>(
    (items, raw): (&'a [markdown::Item], &'a str),
    appearance: Appearance,
    // The in-document Find bar's state, plus what to highlight when it isn't open (task #38):
    // the folder search bar's own content-search query, via `State::content_highlight` —
    // empty otherwise.
    (find, highlight): (&'a FindState, &'a str),
    selection: Option<Selection>,
    drag: Drag,
    text: TextSetting,
    // The document's loaded images; its `mermaid` fences' render states; and which of those
    // fences a right-click toggled to show their source instead of the drawn diagram (STORY-056).
    (images, diagrams, diagrams_shown_as_source): (
        &'a ImageStore,
        &'a DiagramStore,
        &'a std::collections::BTreeSet<String>,
    ),
) -> Element<'a, Message> {
    let TextSetting {
        measure,
        font,
        reserve_right,
        zoom,
        focused,
        frontmatter: show_frontmatter,
        line_numbers,
    } = text;
    let body_font = fonts::body(font);
    let (inline_code_background, inline_code_border, inline_code_color) =
        theme::inline_code(appearance);
    let settings = markdown::Settings::with_text_size(
        16.0 * zoom,
        markdown::Style {
            font: body_font,
            inline_code_highlight: markdown::Highlight {
                background: iced::Background::Color(inline_code_background),
                border: inline_code_border,
            },
            inline_code_color,
            ..markdown::Style::from_palette(theme::palette(appearance))
        },
    );
    let body_ratio = typography::body_ratio(settings.text_size.0, measure);
    let mut content: Column<'_, Message> = column![].spacing(settings.spacing);
    let mut heading_index = 0;
    // Drawn as plain `text`, so neither takes part in selection or find.
    let mono = fonts::body(FontChoice::Mono);
    let muted = theme::colors(appearance).text_muted;
    if let Some(header) = frontmatter::header(raw).filter(|_| show_frontmatter) {
        content = content.push(
            iced::widget::text(header)
                .font(mono)
                .size(13.0 * zoom)
                .color(muted),
        );
    }
    let lines = if line_numbers {
        block_lines(raw)
    } else {
        Vec::new()
    };
    let number_width = lines.last().map_or(0, |line| line.to_string().len());
    let mut lines = lines.into_iter();
    // A source paragraph containing an image fragments into several sibling `Paragraph`/`Image`
    // items here (see `domain::paragraph`'s module comment), so `item_index` does not always
    // advance by one: `paragraph_group` below says how many sibling items the current source
    // paragraph accounts for.
    let paragraph_sources = paragraph::top_level_paragraph_sources(raw);
    let mut source_index = 0;
    let mut item_index = 0;
    while item_index < items.len() {
        let item = &items[item_index];
        let group = if matches!(
            item,
            markdown::Item::Paragraph(_) | markdown::Item::Image { .. }
        ) {
            let source = paragraph_sources
                .get(source_index)
                .map(String::as_str)
                .unwrap_or_default();
            source_index += 1;
            paragraph::segments(source)
        } else {
            None
        };
        let focused_link = match focused {
            Some(focus::Target::Link { item, nth }) if item == item_index => Some(nth),
            _ => None,
        };
        let rendered: Element<'a, Message> = if let Some(segments) = &group {
            render_image_paragraph(segments, appearance, images, settings)
        } else {
            let active = find.matches.get(find.active).and_then(|block| {
                (*block == item_index).then(|| {
                    find.matches[..find.active]
                        .iter()
                        .filter(|&&i| i == item_index)
                        .count()
                })
            });
            let viewer = FindViewer::new(
                if find.visible { &find.query } else { highlight },
                active,
                appearance,
                item_index,
                selection,
                drag,
            )
            .with_body_ratio(body_ratio)
            .with_font(body_font)
            .with_images(images)
            .with_diagrams(diagrams, diagrams_shown_as_source)
            .with_focused_link(focused_link);
            markdown::view_with([item], settings, &viewer)
        };
        let advance = group
            .as_ref()
            .map_or(1, |segments| sibling_item_count(segments));
        let ringed = focused == Some(focus::Target::Item(item_index));
        let field = container(rendered).id(format!("document-find-{item_index}"));
        let field = if ringed {
            field.style(move |_theme| theme::focus_ring_style(appearance))
        } else {
            field
        };
        let field: Element<'a, Message> = match lines.next() {
            Some(line) => row![
                iced::widget::text(format!("{line:>number_width$}"))
                    .font(mono)
                    .size(13.0 * zoom)
                    // As tall as a body line, so the two first lines sit level.
                    .line_height(LineHeight::Absolute((16.0 * zoom * body_ratio).into()))
                    .color(muted),
                field,
            ]
            .spacing(spacing::UNIT)
            // A rule is thinner than its number; centre them so the two line up.
            .align_y(if matches!(item, markdown::Item::Rule) {
                iced::alignment::Vertical::Center
            } else {
                iced::alignment::Vertical::Top
            })
            .into(),
            None => field.into(),
        };
        if matches!(item, markdown::Item::Heading(..)) {
            let top_padding = if item_index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            };
            content = content.push(
                container(field)
                    .id(format!("document-heading-{heading_index}"))
                    .padding(Padding {
                        top: top_padding,
                        ..Padding::ZERO
                    }),
            );
            heading_index += 1;
        } else {
            content = content.push(field);
        }
        item_index += advance;
    }
    let preview = scrollable(container(content).padding(Padding {
        top: spacing::units(2.0),
        right: budget::SCROLLBAR_CLEARANCE + reserve_right,
        bottom: spacing::units(2.0),
        left: PREVIEW_INSET,
    }))
    .id(DOC_SCROLL)
    .on_scroll(Message::PreviewScrolled)
    .width(Fill)
    .height(Fill);
    let preview = SelectionArea::new(
        preview,
        drag.selecting,
        Message::SelectionPressedBlank,
        Message::SelectionEnded,
        Message::SelectionAutoScroll,
    );
    ContextArea::new(preview, |at| {
        Message::OpenContextMenu(ContextTarget::Preview, at)
    })
    .into()
}

/// Renders a `plugin::ParsedDocument`'s elements (task #69) in the bundled monospace face —
/// a plain-text task format reads better with aligned columns than with a proportional body
/// font — mapping each `SemanticStyle` to a theme color via `ui::theme::colors` (the plugin
/// never names a color itself). A status run also gets a short glyph prefix so the five task
/// states stay distinguishable without relying on color alone (task #69 §3 "Do not rely
/// exclusively on color"), and is clickable: left click cycles it to the plugin's next status
/// (`Message::PluginStatusCycled`), right click opens a menu to set a specific one
/// (`Message::PluginStatusMenuRequested`/`PluginStatusSet`).
///
/// Deliberately simpler than `render_markdown` otherwise: no find-in-document or text-selection
/// integration yet (see `docs/arch/PLUGINS.md`).
/// Splits `elements` on `LineBreak` into the lines `render_plugin_document` and
/// `plugin_leaf_texts` both render/select one leaf per, each element paired with its own index
/// into `elements` (what `Message::PluginStatusCycled`/`Document::cycle_plugin_status` key a
/// status edit on). A `GroupHeading` is already its own line in every parser output today (it
/// is always emitted with a `LineBreak` on both sides), so no special-casing is needed here.
fn plugin_lines(
    elements: &[crate::plugin::PluginElement],
) -> Vec<Vec<(usize, &crate::plugin::PluginElement)>> {
    let mut lines = Vec::new();
    let mut current = Vec::new();
    for (index, element) in elements.iter().enumerate() {
        if matches!(element, crate::plugin::PluginElement::LineBreak) {
            lines.push(std::mem::take(&mut current));
        } else {
            current.push((index, element));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// The plain text of every line a `plugin::ParsedDocument` renders as, paired with the `BlockId`
/// it renders under — the `.xit` equivalent of `ui::find_viewer::leaf_texts`, read back the same
/// way for copy, Select All and selection-range math. A status run's own `[c]` bracket text is
/// left out: it renders as a clickable control (see `render_plugin_document`), not as selectable
/// prose, so its text is never part of what gets copied either.
pub(crate) fn plugin_leaf_texts(
    elements: &[crate::plugin::PluginElement],
) -> Vec<(BlockId, String)> {
    use crate::plugin::{PluginElement, SemanticStyle};
    plugin_lines(elements)
        .into_iter()
        .enumerate()
        .map(|(line, elements)| {
            let text = elements
                .into_iter()
                .filter_map(|(_, element)| match element {
                    PluginElement::Run { text, style, .. }
                        if !matches!(style, SemanticStyle::Status(_)) =>
                    {
                        Some(text.as_str())
                    }
                    PluginElement::GroupHeading { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            (
                BlockId {
                    item: line,
                    leaf: 0,
                },
                text,
            )
        })
        .collect()
}

pub(crate) fn render_plugin_document(
    elements: &[crate::plugin::PluginElement],
    appearance: Appearance,
    zoom: f32,
    selection: Option<Selection>,
    drag: Drag,
) -> Element<'_, Message> {
    use crate::plugin::{PluginElement, SemanticStyle, StatusKind};
    use crate::ui::anchor_area::AnchorArea;
    use crate::ui::selectable_text::SelectableText;
    use iced::Pixels;
    use iced::advanced::text::Span;
    use iced::widget::{markdown::Uri, rich_text};

    let colors = theme::colors(appearance);
    let size = 16.0 * zoom;
    let mono = fonts::mono();
    let color_of = |style: SemanticStyle| -> iced::Color {
        match style {
            SemanticStyle::Body | SemanticStyle::Status(_) | SemanticStyle::GroupHeading => {
                colors.text
            }
            SemanticStyle::Priority(_) | SemanticStyle::Invalid => colors.danger,
            SemanticStyle::TagName | SemanticStyle::TagValue => colors.accent,
            SemanticStyle::DueDate => colors.warning,
            SemanticStyle::Muted => colors.text_muted,
        }
    };
    let status_glyph = |kind: StatusKind| -> &'static str {
        match kind {
            StatusKind::Open => "○",
            StatusKind::Ongoing => "◐",
            StatusKind::Checked => "✓",
            StatusKind::Obsolete => "✗",
            StatusKind::InQuestion => "?",
        }
    };
    let mut content: Column<'_, Message> = column![].spacing(4.0);
    for (line_index, line) in plugin_lines(elements).into_iter().enumerate() {
        let block = BlockId {
            item: line_index,
            leaf: 0,
        };
        let mut row_widget: row::Row<'_, Message> = row![].spacing(4.0);
        let mut spans: Vec<Span<'static, Uri>> = Vec::new();
        let mut plain = String::new();
        let mut leaf_size = size;
        for (element_index, element) in line {
            match element {
                PluginElement::GroupHeading { text: heading, .. } => {
                    leaf_size = size * 1.15;
                    spans.push(
                        Span::new(heading.clone())
                            .color(color_of(SemanticStyle::GroupHeading))
                            .font(mono),
                    );
                    plain.push_str(heading);
                }
                PluginElement::Run {
                    text: run_text,
                    style,
                    ..
                } => {
                    if let SemanticStyle::Status(kind) = style {
                        let (kind, color) = (*kind, color_of(*style));
                        let label = format!("{} {run_text}", status_glyph(kind));
                        let widget: Element<'_, Message> =
                            text(label).size(size).color(color).font(mono).into();
                        let clickable = AnchorArea::new(widget, move |_bounds| {
                            Message::PluginStatusCycled(element_index)
                        });
                        let clickable = AnchorArea::on_right_press(clickable, move |bounds| {
                            Message::PluginStatusMenuRequested(element_index, kind, bounds)
                        });
                        row_widget = row_widget.push(clickable);
                    } else {
                        spans.push(
                            Span::new(run_text.clone())
                                .color(color_of(*style))
                                .font(mono),
                        );
                        plain.push_str(run_text);
                    }
                }
                PluginElement::LineBreak => {}
            }
        }
        if !spans.is_empty() {
            let selected = selection.and_then(|selection| selection.range_in(block, plain.len()));
            let mut count = 0;
            let spans = syntax::slice(spans, &plain, "", None, &mut count, selected, appearance);
            let size_px = Pixels(leaf_size);
            let inner = rich_text(spans.clone()).font(mono).size(size_px);
            let leaf = SelectableText::new(
                inner,
                spans,
                block,
                size_px,
                Some(mono),
                drag,
                Message::from,
            );
            row_widget = row_widget.push(Element::from(leaf));
        }
        content = content.push(row_widget);
    }
    let preview = scrollable(container(content).padding(Padding {
        top: spacing::units(2.0),
        right: budget::SCROLLBAR_CLEARANCE,
        bottom: spacing::units(2.0),
        left: PREVIEW_INSET,
    }))
    .id(DOC_SCROLL)
    .on_scroll(Message::PreviewScrolled)
    .width(Fill)
    .height(Fill);
    let preview = SelectionArea::new(
        preview,
        drag.selecting,
        Message::SelectionPressedBlank,
        Message::SelectionEnded,
        Message::SelectionAutoScroll,
    );
    ContextArea::new(preview, |at| {
        Message::OpenContextMenu(ContextTarget::Preview, at)
    })
    .into()
}

/// How many sibling `Paragraph`/`Image` items `iced::widget::markdown::parse` produces for a
/// source paragraph with these segments: one per image (each one drains whatever text precedes
/// it into its own alt, including any image before it) and, only when the paragraph ends with
/// text after the last image, one more for that trailing run. See `domain::paragraph`'s module
/// comment for why this mirrors iced's parser instead of patching it.
fn sibling_item_count(segments: &[Segment]) -> usize {
    let images = segments
        .iter()
        .filter(|segment| matches!(segment, Segment::Image { .. }))
        .count();
    let trailing_text = matches!(segments.last(), Some(Segment::Text(_)));
    images + usize::from(trailing_text)
}

/// Renders a paragraph's images and surrounding text ourselves (issue #29), since `iced`'s own
/// `markdown::Viewer` only ever sees the single-image-per-paragraph tree its parser already
/// produced. Does not participate in find-in-document highlighting or text selection, unlike the
/// rest of the preview — a scoped trade-off for the badge-row/linked-image/inline-image cases
/// this covers, which are rarely long passages of prose.
fn render_image_paragraph<'a>(
    segments: &[Segment],
    appearance: Appearance,
    images: &'a ImageStore,
    settings: markdown::Settings,
) -> Element<'a, Message> {
    let colors = theme::colors(appearance);
    let text_size = settings.text_size;
    let spacing = settings.spacing.0;
    let draw = |url: &str, alt: &str, link: Option<&str>| -> Element<'a, Message> {
        let alt = alt.to_string();
        let target = images.target(url);
        let inner: Element<'a, Message> = match images.slot(url) {
            Some(Slot::Ready(Loaded::Raster(handle))) => {
                container(image(handle.clone()).content_fit(ContentFit::Contain)).into()
            }
            Some(Slot::Ready(Loaded::Svg(handle))) => container(
                svg(handle.clone())
                    .width(Length::Shrink)
                    .height(Length::Shrink)
                    .content_fit(ContentFit::Contain),
            )
            .into(),
            Some(Slot::Loading) => container(
                text("Loading image…")
                    .size(text_size)
                    .color(colors.text_muted),
            )
            .padding(spacing)
            .into(),
            Some(Slot::Blocked) => container(
                column![
                    text("Remote image not loaded")
                        .size(text_size)
                        .color(colors.text_muted),
                    button(text("Load images").size(text_size * 0.9))
                        .on_press(Message::AllowRemoteImages),
                ]
                .align_x(iced::alignment::Horizontal::Center)
                .spacing(spacing),
            )
            .padding(spacing)
            .into(),
            Some(Slot::Failed(reason)) => container(
                text(reason.clone())
                    .size(text_size * 0.85)
                    .color(colors.text_muted),
            )
            .into(),
            None => container(
                text(if alt.is_empty() {
                    "Image".to_string()
                } else {
                    alt
                })
                .size(text_size)
                .color(colors.text_muted),
            )
            .into(),
        };
        let menu: Element<'a, Message> = match target {
            Some(target) => ContextArea::reporting(inner, move || {
                Message::from(ImageMenu {
                    target: target.clone(),
                })
            })
            .into(),
            None => inner,
        };
        match link {
            Some(url) => mouse_area(menu)
                .on_press(Message::LinkClicked(url.to_string()))
                .into(),
            None => menu,
        }
    };
    match paragraph::layout(segments) {
        Layout::Image => match &segments[0] {
            Segment::Image { url, alt, link } => draw(url, alt, link.as_deref()),
            Segment::Text(_) => unreachable!("Layout::Image only for a single Image segment"),
        },
        Layout::Row => {
            let children = segments.iter().filter_map(|segment| match segment {
                Segment::Image { url, alt, link } => Some(draw(url, alt, link.as_deref())),
                Segment::Text(_) => None,
            });
            row(children).spacing(spacing).wrap().into()
        }
        Layout::Stacked => {
            let mut content = column![].spacing(spacing);
            for segment in segments {
                content = content.push(match segment {
                    Segment::Text(body) => text(body.clone()).size(text_size).into(),
                    Segment::Image { url, alt, link } => draw(url, alt, link.as_deref()),
                });
            }
            content.into()
        }
    }
}

#[cfg(test)]
mod plugin_tests {
    use super::*;
    use crate::plugin::{DocumentPlugin, xit};

    #[test]
    fn a_status_runs_bracket_text_is_left_out_of_its_leaf_but_the_rest_of_the_line_is_kept() {
        let parsed = xit::XitPlugin.parse("[ ] Buy milk #errand\n[x] Done");
        let leaves = plugin_leaf_texts(&parsed.elements);
        assert_eq!(
            leaves,
            vec![
                (BlockId { item: 0, leaf: 0 }, "Buy milk #errand".to_string()),
                (BlockId { item: 1, leaf: 0 }, "Done".to_string()),
            ]
        );
    }

    #[test]
    fn a_group_heading_is_its_own_leaf() {
        let parsed = xit::XitPlugin.parse("Errands\n\n[ ] Buy milk");
        let leaves = plugin_leaf_texts(&parsed.elements);
        assert_eq!(
            leaves,
            vec![
                (BlockId { item: 0, leaf: 0 }, "Errands".to_string()),
                (BlockId { item: 1, leaf: 0 }, String::new()),
                (BlockId { item: 2, leaf: 0 }, "Buy milk".to_string()),
            ]
        );
    }

    #[test]
    fn plugin_lines_groups_elements_between_line_breaks_by_original_index() {
        let parsed = xit::XitPlugin.parse("[ ] a\n[x] b");
        let lines = plugin_lines(&parsed.elements);
        assert_eq!(lines.len(), 2);
        let first_indices: Vec<usize> = lines[0].iter().map(|(index, _)| *index).collect();
        assert_eq!(first_indices, vec![0, 1]);
    }
}
