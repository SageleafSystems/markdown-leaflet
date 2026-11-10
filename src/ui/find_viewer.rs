// SPDX-License-Identifier: GPL-3.0-or-later
//! A markdown viewer that highlights in-document find matches.

use crate::domain::find;
use crate::ui::theme::Appearance;
use iced::widget::{column, container, markdown, rich_text, scrollable};
use iced::{Element, Fill, Padding};
use std::cell::Cell;

pub struct FindViewer<'a> {
    query: &'a str,
    active: Option<usize>,
    appearance: Appearance,
    count: Cell<usize>,
}

impl<'a> FindViewer<'a> {
    /// Matches seen so far across the spans rendered through this viewer.
    pub fn count(&self) -> usize {
        self.count.get()
    }

    pub fn new(query: &'a str, active: Option<usize>, appearance: Appearance) -> Self {
        Self {
            query,
            active,
            appearance,
            count: Cell::new(0),
        }
    }

    fn spans(
        &self,
        content: &markdown::Text,
        style: markdown::Style,
    ) -> Vec<iced::widget::text::Span<'static, markdown::Uri>> {
        let styled = content.spans(style);
        if self.query.is_empty() {
            return styled.to_vec();
        }
        let visible = styled
            .iter()
            .map(|span| span.text.as_ref())
            .collect::<String>();
        let ranges = find::match_ranges(&visible, self.query);
        let first = self.count.get();
        self.count.set(first + ranges.len());
        let mut output = Vec::new();
        let mut span_start = 0;
        for source in styled.iter() {
            let value = source.text.as_ref();
            let span_end = span_start + value.len();
            let mut boundaries = vec![span_start, span_end];
            for range in &ranges {
                if range.start > span_start && range.start < span_end {
                    boundaries.push(range.start);
                }
                if range.end > span_start && range.end < span_end {
                    boundaries.push(range.end);
                }
            }
            boundaries.sort_unstable();
            boundaries.dedup();
            for pair in boundaries.windows(2) {
                let start = pair[0];
                let end = pair[1];
                let mut part = source.clone();
                part.text = value[start - span_start..end - span_start]
                    .to_string()
                    .into();
                if let Some((index, _)) = ranges
                    .iter()
                    .enumerate()
                    .find(|(_, range)| range.start <= start && end <= range.end)
                {
                    let color = if self.active == Some(first + index) {
                        self.appearance.colors.accent
                    } else {
                        self.appearance.colors.warning
                    };
                    part = part
                        .background(color)
                        .color(self.appearance.colors.on_accent);
                }
                output.push(part);
            }
            if value.is_empty() {
                let mut part = source.clone();
                part.text = String::new().into();
                output.push(part);
            }
            span_start = span_end;
        }
        output
    }
}

impl<'a, M: From<markdown::Uri> + 'a> markdown::Viewer<'a, M> for FindViewer<'a> {
    fn on_link_click(url: markdown::Uri) -> M {
        M::from(url)
    }

    fn heading(
        &self,
        settings: markdown::Settings,
        level: &'a markdown::HeadingLevel,
        content: &'a markdown::Text,
        index: usize,
    ) -> Element<'a, M> {
        let size = match level {
            markdown::HeadingLevel::H1 => settings.h1_size,
            markdown::HeadingLevel::H2 => settings.h2_size,
            markdown::HeadingLevel::H3 => settings.h3_size,
            markdown::HeadingLevel::H4 => settings.h4_size,
            markdown::HeadingLevel::H5 => settings.h5_size,
            markdown::HeadingLevel::H6 => settings.h6_size,
        };
        container(
            rich_text(self.spans(content, settings.style))
                .on_link_click(Self::on_link_click)
                .size(size),
        )
        .padding(Padding {
            top: if index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            },
            ..Padding::ZERO
        })
        .into()
    }

    fn paragraph(&self, settings: markdown::Settings, content: &markdown::Text) -> Element<'a, M> {
        rich_text(self.spans(content, settings.style))
            .size(settings.text_size)
            .on_link_click(Self::on_link_click)
            .into()
    }

    fn code_block(
        &self,
        settings: markdown::Settings,
        _language: Option<&'a str>,
        _code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, M> {
        container(
            scrollable(
                container(column(lines.iter().map(|line| {
                    rich_text(self.spans(line, settings.style))
                        .font(settings.style.code_block_font)
                        .size(settings.code_size)
                        .on_link_click(Self::on_link_click)
                        .into()
                })))
                .padding(settings.code_size),
            )
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default()
                    .width(settings.code_size / 2)
                    .scroller_width(settings.code_size / 2),
            )),
        )
        .width(Fill)
        .padding(settings.code_size / 4)
        .class(<iced::Theme as markdown::Catalog>::code_block())
        .into()
    }

    fn image(
        &self,
        settings: markdown::Settings,
        _url: &'a markdown::Uri,
        _title: &'a str,
        alt: &markdown::Text,
    ) -> Element<'a, M> {
        container(rich_text(self.spans(alt, settings.style)).on_link_click(Self::on_link_click))
            .padding(settings.spacing.0)
            .class(<iced::Theme as markdown::Catalog>::code_block())
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme;

    #[test]
    fn counts_rendered_matches_in_nested_markdown() {
        let source = "# Find\n\nA **fi**nd and FIND.\n\n- find in a list\n\n| Name |\n| --- |\n| find |\n\n```text\nfind\n```";
        let items: Vec<_> = markdown::parse(source).collect();
        let settings = markdown::Settings::with_style(markdown::Style::from_palette(
            theme::palette(Appearance::DARK),
        ));
        let counts: Vec<_> = items
            .iter()
            .map(|item| {
                let viewer = FindViewer::new("find", None, Appearance::DARK);
                let _: Element<'_, markdown::Uri> = markdown::view_with([item], settings, &viewer);
                viewer.count()
            })
            .collect();
        assert_eq!(counts.iter().sum::<usize>(), 6);
        assert_eq!(counts.iter().filter(|&&count| count > 0).count(), 5);
    }
}
