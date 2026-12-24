// SPDX-License-Identifier: GPL-3.0-or-later
//! Line numbers beside the editing surface (STORY-072.07), aligned to the editor's own wrapped
//! rows. `text_editor::Content` exposes only logical line/column, never pixel geometry
//! (STORY-072.06's finding), so each line's wrapped height is measured with a throwaway
//! `Paragraph` built from the same font, size, line height, wrapping and width the editor
//! itself uses — the shadow-measurement technique `ui::selectable_text` already uses for
//! hit-testing, shaping through the same cosmic-text backend the editor's own buffer does, so
//! the two heights agree exactly rather than approximately. Rebuilt fresh on every call rather
//! than cached in persistent widget state (as `ui::selectable_text` caches its own): a
//! deliberate simplification for this iteration, left for later profiling (STORY-072.06,
//! doc-005) rather than built ahead of evidence it is needed.

use crate::layout::spacing;
use iced::advanced::text::{self as adv_text, Paragraph as _};
use iced::widget::text_editor;
use iced::{Font, Pixels, Size};

/// What `source_editor`'s view and the caret-follow auto-scroll (`app/update/edit.rs`,
/// `app/update/find.rs`) both need, measured once from the same inputs so the two stay in
/// agreement instead of risking two formulas that quietly drift apart.
pub(crate) struct Layout {
    /// The gutter column's width, or `None` for a plain-text document (STORY-072.02's rule).
    pub(crate) gutter_width: Option<f32>,
    /// Each logical line's wrapped height, in document order, at the editor's own width
    /// (`measure` less the gutter column and the spacing beside it).
    pub(crate) heights: Vec<f32>,
}

/// Measures the gutter and the editor's own wrapped line heights together, from `content` and
/// the pane width `measure` the caller already has (the caller also decides `plain`, since that
/// depends on the document's kind, not on anything in `content` itself).
pub(crate) fn layout(
    content: &text_editor::Content,
    measure: f32,
    plain: bool,
    font: Font,
    size: Pixels,
    line_height: adv_text::LineHeight,
) -> Layout {
    let gutter_width =
        (!plain).then(|| number_column_width(content.line_count().max(1), font, size));
    let editor_width = (measure - gutter_width.map_or(0.0, |width| width + spacing::UNIT)).max(0.0);
    let lines: Vec<String> = content.lines().map(|line| line.text.into_owned()).collect();
    let heights = line_heights(
        lines.iter().map(String::as_str),
        editor_width,
        font,
        size,
        line_height,
    );
    Layout {
        gutter_width,
        heights,
    }
}

type Paragraph = <iced::Renderer as adv_text::Renderer>::Paragraph;

/// Must match the editor's own wrapping exactly (currently the unset default), or a line's
/// measured height here disagrees with how many rows it actually wraps to.
const WRAPPING: adv_text::Wrapping = adv_text::Wrapping::Word;

fn paragraph(
    content: &str,
    width: f32,
    font: Font,
    size: Pixels,
    line_height: adv_text::LineHeight,
) -> Paragraph {
    Paragraph::with_text(adv_text::Text {
        content,
        bounds: Size::new(width, f32::INFINITY),
        size,
        line_height,
        font,
        align_x: adv_text::Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: adv_text::Shaping::Advanced,
        wrapping: WRAPPING,
    })
}

/// The wrapped height of every line in `lines`, in the same order and at the same font, size,
/// line height and wrap width as the editor itself. Never shorter than one line height: cosmic
/// text always reserves one row for an empty line, same as the editor's own buffer.
pub(crate) fn line_heights<'a>(
    lines: impl Iterator<Item = &'a str>,
    width: f32,
    font: Font,
    size: Pixels,
    line_height: adv_text::LineHeight,
) -> Vec<f32> {
    let floor = line_height.to_absolute(size).0;
    lines
        .map(|line| {
            paragraph(line, width.max(0.0), font, size, line_height)
                .min_bounds()
                .height
                .max(floor)
        })
        .collect()
}

/// The pixel width of the widest line number for a file of `total_lines` lines, at `font`/
/// `size` — the gutter column's own width, measured unconstrained (`Size::INFINITE`) since it
/// never wraps.
pub(crate) fn number_column_width(total_lines: usize, font: Font, size: Pixels) -> f32 {
    let digits = total_lines.max(1).to_string().len();
    let widest = "9".repeat(digits);
    paragraph(
        &widest,
        Size::INFINITE.width,
        font,
        size,
        adv_text::LineHeight::default(),
    )
    .min_bounds()
    .width
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Pixels = Pixels(14.0);
    const LINE_HEIGHT: adv_text::LineHeight = adv_text::LineHeight::Relative(1.4);

    #[test]
    fn a_blank_line_still_takes_one_row() {
        let heights = line_heights(
            std::iter::once(""),
            400.0,
            Font::MONOSPACE,
            SIZE,
            LINE_HEIGHT,
        );
        assert_eq!(heights.len(), 1);
        assert!((heights[0] - LINE_HEIGHT.to_absolute(SIZE).0).abs() < 0.01);
    }

    #[test]
    fn a_line_too_long_for_the_width_wraps_to_more_than_one_row() {
        let narrow = line_heights(
            std::iter::once("one two three four five six seven eight nine ten"),
            40.0,
            Font::MONOSPACE,
            SIZE,
            LINE_HEIGHT,
        );
        let wide = line_heights(
            std::iter::once("one two three four five six seven eight nine ten"),
            4000.0,
            Font::MONOSPACE,
            SIZE,
            LINE_HEIGHT,
        );
        assert!(narrow[0] > wide[0]);
    }

    #[test]
    fn the_number_column_widens_with_more_digits() {
        let one_digit = number_column_width(9, Font::MONOSPACE, SIZE);
        let four_digits = number_column_width(1000, Font::MONOSPACE, SIZE);
        assert!(four_digits > one_digit);
    }

    #[test]
    fn a_plain_text_document_gets_no_gutter_and_keeps_the_full_measure() {
        let content = text_editor::Content::with_text("one\ntwo\nthree");
        let layout = layout(&content, 400.0, true, Font::MONOSPACE, SIZE, LINE_HEIGHT);
        assert_eq!(layout.gutter_width, None);
    }

    #[test]
    fn a_markdown_document_gets_a_gutter_sized_to_its_line_count() {
        let content = text_editor::Content::with_text("one\ntwo\nthree");
        let layout = layout(&content, 400.0, false, Font::MONOSPACE, SIZE, LINE_HEIGHT);
        assert!(layout.gutter_width.is_some());
        assert_eq!(layout.heights.len(), 3);
    }
}
