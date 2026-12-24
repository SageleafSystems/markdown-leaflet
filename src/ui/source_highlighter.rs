// SPDX-License-Identifier: GPL-3.0-or-later
//! The editor's highlighter: syntax coloring with Find matches recolored and bolded on top.
//! `text_editor` hides its selection while the Find box has focus and a highlight has no
//! background, so text color and weight are what mark a match.

use crate::domain::find;
use iced::advanced::text::highlighter::{Format, Highlighter};
use iced::{Color, Font, font};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Settings {
    /// `None` leaves the text uncolored (plain-text files).
    pub syntax: Option<iced::highlighter::Settings>,
    /// Empty marks nothing.
    pub query: String,
    /// The active match, as (line, nth match on that line).
    pub active: Option<(usize, usize)>,
    pub font: Font,
    pub match_color: Color,
    pub active_color: Color,
}

pub(crate) struct SourceHighlighter {
    settings: Settings,
    syntax: Option<iced::highlighter::Highlighter>,
    line: usize,
}

impl Highlighter for SourceHighlighter {
    type Settings = Settings;
    type Highlight = Format<Font>;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Format<Font>)>;

    fn new(settings: &Settings) -> Self {
        Self {
            settings: settings.clone(),
            syntax: settings
                .syntax
                .as_ref()
                .map(iced::highlighter::Highlighter::new),
            line: 0,
        }
    }

    fn update(&mut self, settings: &Settings) {
        *self = Self::new(settings);
    }

    fn change_line(&mut self, line: usize) {
        self.line = match &mut self.syntax {
            // It may rewind further than asked, to its nearest cached state.
            Some(syntax) => {
                syntax.change_line(line);
                syntax.current_line()
            }
            None => line,
        };
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let settings = &self.settings;
        let mut spans: Vec<_> = self.syntax.as_mut().map_or_else(Vec::new, |syntax| {
            syntax
                .highlight_line(line)
                .map(|(range, highlight)| {
                    let format = Format {
                        color: highlight.color(),
                        font: highlight.font().map(|face| Font {
                            family: settings.font.family,
                            ..face
                        }),
                    };
                    (range, format)
                })
                .collect()
        });
        // Later spans win where they overlap, so matches go last.
        for (nth, range) in find::match_ranges(line, &settings.query)
            .into_iter()
            .enumerate()
        {
            let color = if settings.active == Some((self.line, nth)) {
                settings.active_color
            } else {
                settings.match_color
            };
            let format = Format {
                color: Some(color),
                font: Some(Font {
                    weight: font::Weight::Bold,
                    ..settings.font
                }),
            };
            spans.push((range, format));
        }
        self.line += 1;
        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(query: &str, active: Option<(usize, usize)>) -> Settings {
        Settings {
            syntax: None,
            query: query.to_string(),
            active,
            font: Font::MONOSPACE,
            match_color: Color::BLACK,
            active_color: Color::WHITE,
        }
    }

    #[test]
    fn matches_are_marked_and_the_active_one_differs() {
        let mut highlighter = SourceHighlighter::new(&settings("ab", Some((1, 1))));
        let first: Vec<_> = highlighter.highlight_line("ab ab").collect();
        let second: Vec<_> = highlighter.highlight_line("ab AB").collect();
        let colors = |spans: &[(Range<usize>, Format<Font>)]| {
            spans
                .iter()
                .map(|(range, format)| (range.clone(), format.color))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            colors(&first),
            [(0..2, Some(Color::BLACK)), (3..5, Some(Color::BLACK))]
        );
        assert_eq!(
            colors(&second),
            [(0..2, Some(Color::BLACK)), (3..5, Some(Color::WHITE))]
        );
    }

    #[test]
    fn an_empty_query_marks_nothing() {
        let mut highlighter = SourceHighlighter::new(&settings("", None));
        assert_eq!(highlighter.highlight_line("anything").count(), 0);
        assert_eq!(highlighter.current_line(), 1);
    }
}
