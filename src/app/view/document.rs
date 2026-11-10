// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{FindState, Message};
use crate::ui::find_viewer::FindViewer;
use crate::ui::locate_heading::DOC_SCROLL;
use crate::ui::theme;
use crate::ui::theme::Appearance;
use iced::widget::{Column, column, container, markdown, scrollable};
use iced::{Element, Fill, Padding};

pub(crate) fn render_markdown<'a>(
    items: &'a [markdown::Item],
    appearance: Appearance,
    find: &'a FindState,
) -> Element<'a, Message> {
    let settings =
        markdown::Settings::with_style(markdown::Style::from_palette(theme::palette(appearance)));
    let mut content: Column<'_, Message> = column![].spacing(settings.spacing);
    let mut heading_index = 0;
    for (item_index, item) in items.iter().enumerate() {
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
        );
        let rendered: Element<'_, Message> = markdown::view_with([item], settings, &viewer);
        if matches!(item, markdown::Item::Heading(..)) {
            let top_padding = if item_index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            };
            content = content.push(
                container(container(rendered).id(format!("document-find-{item_index}")))
                    .id(format!("document-heading-{heading_index}"))
                    .padding(Padding {
                        top: top_padding,
                        ..Padding::ZERO
                    }),
            );
            heading_index += 1;
        } else {
            content = content.push(container(rendered).id(format!("document-find-{item_index}")));
        }
    }
    scrollable(container(content).padding(16))
        .id(DOC_SCROLL)
        .width(Fill)
        .height(Fill)
        .into()
}
