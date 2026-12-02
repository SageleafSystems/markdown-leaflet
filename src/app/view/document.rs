// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{ContextTarget, FindState, Message};
use crate::config::FontChoice;
use crate::domain::focus;
use crate::domain::paragraph::{self, Layout, Segment};
use crate::domain::selection::Selection;
use crate::layout::{budget, spacing, typography};
use crate::ui::context_area::ContextArea;
use crate::ui::find_viewer::FindViewer;
use crate::ui::fonts;
use crate::ui::images::{ImageMenu, ImageStore, Loaded, Slot};
use crate::ui::locate_heading::DOC_SCROLL;
use crate::ui::selectable_text::Drag;
use crate::ui::selection_area::SelectionArea;
use crate::ui::theme;
use crate::ui::theme::Appearance;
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
}

pub(crate) fn render_markdown<'a>(
    (items, raw): (&'a [markdown::Item], &'a str),
    appearance: Appearance,
    find: &'a FindState,
    selection: Option<Selection>,
    drag: Drag,
    text: TextSetting,
    images: &'a ImageStore,
) -> Element<'a, Message> {
    let TextSetting {
        measure,
        font,
        reserve_right,
        zoom,
        focused,
    } = text;
    let body_font = fonts::body(font);
    let settings = markdown::Settings::with_text_size(
        16.0 * zoom,
        markdown::Style {
            font: body_font,
            ..markdown::Style::from_palette(theme::palette(appearance))
        },
    );
    let body_ratio = typography::body_ratio(settings.text_size.0, measure);
    let mut content: Column<'_, Message> = column![].spacing(settings.spacing);
    let mut heading_index = 0;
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
                if find.visible { &find.query } else { "" },
                active,
                appearance,
                item_index,
                selection,
                drag,
            )
            .with_body_ratio(body_ratio)
            .with_font(body_font)
            .with_images(images)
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
        Message::SelectionCleared,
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
/// integration yet (see `docs/PLUGINS.md`).
pub(crate) fn render_plugin_document(
    elements: &[crate::plugin::PluginElement],
    appearance: Appearance,
    zoom: f32,
) -> Element<'_, Message> {
    use crate::plugin::{PluginElement, SemanticStyle, StatusKind};
    use crate::ui::anchor_area::AnchorArea;
    let colors = theme::colors(appearance);
    let size = 16.0 * zoom;
    let mono = fonts::mono();
    let style_of = |style: SemanticStyle| -> (iced::Color, bool) {
        match style {
            SemanticStyle::Body => (colors.text, false),
            SemanticStyle::Status(_) | SemanticStyle::GroupHeading => (colors.text, true),
            SemanticStyle::Priority(_) => (colors.danger, true),
            SemanticStyle::TagName | SemanticStyle::TagValue => (colors.accent, false),
            SemanticStyle::DueDate => (colors.warning, false),
            SemanticStyle::Muted => (colors.text_muted, false),
            SemanticStyle::Invalid => (colors.danger, false),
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
    let mut line: row::Row<'_, Message> = row![].spacing(4.0);
    let mut line_has_content = false;
    for (index, element) in elements.iter().enumerate() {
        match element {
            PluginElement::LineBreak => {
                content = content.push(line);
                line = row![].spacing(4.0);
                line_has_content = false;
            }
            PluginElement::GroupHeading { text: heading, .. } => {
                let (color, _) = style_of(SemanticStyle::GroupHeading);
                content = content.push(
                    text(heading.clone())
                        .size(size * 1.15)
                        .color(color)
                        .font(mono),
                );
                line_has_content = true;
            }
            PluginElement::Run {
                text: run_text,
                style,
                ..
            } => {
                let (color, emphasize) = style_of(*style);
                let mut label = text(run_text.clone()).size(size).color(color).font(mono);
                if emphasize {
                    label = label.font(mono);
                }
                if let SemanticStyle::Status(kind) = style {
                    let kind = *kind;
                    let glyph: Element<'_, Message> =
                        text(status_glyph(kind)).size(size).color(color).into();
                    let clickable =
                        AnchorArea::new(glyph, move |_bounds| Message::PluginStatusCycled(index));
                    let clickable = AnchorArea::on_right_press(clickable, move |bounds| {
                        Message::PluginStatusMenuRequested(index, kind, bounds)
                    });
                    line = line.push(clickable);
                }
                line = line.push(label);
                line_has_content = true;
            }
        }
    }
    if line_has_content {
        content = content.push(line);
    }
    let preview = scrollable(container(content).padding(Padding {
        top: spacing::units(2.0),
        right: budget::SCROLLBAR_CLEARANCE,
        bottom: spacing::units(2.0),
        left: PREVIEW_INSET,
    }))
    .width(Fill)
    .height(Fill);
    preview.into()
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
