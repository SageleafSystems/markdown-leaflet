// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{Message, chrome_size};
use crate::domain::document::{Document, human_size};
use crate::domain::outline::OutlineEntry;
use crate::layout::spacing;
use crate::ui::theme;
use crate::ui::theme::Appearance;
use iced::widget::{Space, button, column, row, scrollable, text};
use iced::{Element, Fill};

pub(crate) fn outline_sidebar(
    outline: &[OutlineEntry],
    appearance: Appearance,
) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    if outline.is_empty() {
        return column![
            text("OUTLINE")
                .size(chrome_size(11.0))
                .color(colors.text_muted),
            text("No headings.")
                .size(chrome_size(13.0))
                .color(colors.text_muted),
        ]
        .spacing(spacing::units(1.5))
        .into();
    }

    let list = outline.iter().fold(
        column![
            text("OUTLINE")
                .size(chrome_size(11.0))
                .color(colors.text_muted)
        ]
        .spacing(spacing::list::ROW_GAP),
        |col, entry| {
            let indent = (entry.level.saturating_sub(1)) as f32 * spacing::list::HEADING_INDENT;
            col.push(row![
                Space::new().width(indent),
                button(text(entry.title.clone()).size(chrome_size(13.0)))
                    .style(theme::sidebar_row(appearance, false))
                    .padding(spacing::list::HEADING_ROW_PAD)
                    .width(Fill)
                    .on_press(Message::JumpToHeading(entry.index)),
            ])
        },
    );

    scrollable(list).into()
}

/// Right-hand metadata panel toggled by the toolbar's info button, mirroring
/// the reference app's "Inspector panel" feature.
pub(crate) fn inspector_panel(doc: &Document, appearance: Appearance) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let name = doc
        .path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let location = doc
        .path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let words = doc.raw.split_whitespace().count();
    let headings = doc.outline.len();

    fn row_label<'a>(
        label: &'a str,
        value: String,
        colors: &theme::Colors,
    ) -> Element<'a, Message> {
        column![
            text(label).size(chrome_size(11.0)).color(colors.text_muted),
            text(value).size(chrome_size(13.0)),
        ]
        .spacing(spacing::GAP_TIGHT)
        .into()
    }

    column![
        text("DOCUMENT DETAILS")
            .size(chrome_size(11.0))
            .color(colors.text_muted),
        row_label("Name", name, &colors),
        row_label("Location", location, &colors),
        row_label("Size", human_size(doc.size), &colors),
        row_label(
            "Modified",
            doc.modified_ago().unwrap_or_else(|| "unknown".to_string()),
            &colors
        ),
        row_label("Headings", headings.to_string(), &colors),
        row_label("Words", words.to_string(), &colors),
    ]
    .spacing(spacing::GAP_SECTION)
    .into()
}
