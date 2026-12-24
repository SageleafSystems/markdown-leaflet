// SPDX-License-Identifier: GPL-3.0-or-later
//! The source line each top-level preview block starts on (STORY-049).

use pulldown_cmark::{Event, Options, Parser, Tag};

/// 1-based start line of every top-level block the preview renders, in order. A paragraph
/// split into text and image items is one block.
pub fn block_lines(source: &str) -> Vec<usize> {
    // The same options as `iced`'s markdown parser, so both see the same blocks.
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
        | Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;
    let mut lines = Vec::new();
    let mut depth = 0usize;
    // A top-level paragraph's offset, held until something in it is drawn.
    let mut paragraph = None;
    let (mut line, mut counted) = (1, 0);
    let mut push = |offset: usize| {
        line += source[counted..offset].matches('\n').count();
        counted = offset;
        lines.push(line);
    };
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    match tag {
                        Tag::Paragraph => paragraph = Some(range.start),
                        Tag::Heading { .. }
                        | Tag::List(_)
                        | Tag::BlockQuote(_)
                        | Tag::CodeBlock(_)
                        | Tag::Table(_) => push(range.start),
                        _ => {}
                    }
                }
                if matches!(tag, Tag::Image { .. })
                    && let Some(offset) = paragraph.take()
                {
                    push(offset);
                }
                depth += 1;
            }
            Event::End(_) => {
                depth -= 1;
                if depth == 0 {
                    paragraph = None;
                }
            }
            Event::Rule if depth == 0 => push(range.start),
            Event::Text(_) | Event::Code(_) => {
                if let Some(offset) = paragraph.take() {
                    push(offset);
                }
            }
            _ => {}
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_block_gets_the_line_it_starts_on() {
        let source = "# Title\n\nwrapped\nparagraph\n\n- a\n- b\n\n| h |\n|---|\n| c |\n\n> q\n\n---\n\n```\ncode\n```\n";
        assert_eq!(block_lines(source), [1, 3, 6, 9, 13, 15, 17]);
    }

    #[test]
    fn there_is_one_line_per_item_the_preview_parses() {
        let source =
            "# T\n\np\n\n- [x] a\n  - b\n\n> q\n>\n> r\n\n    indented\n\n***\n\n|a|\n|-|\n\n## \n";
        let items = iced::widget::markdown::parse(source).count();
        assert_eq!(block_lines(source).len(), items);
    }

    #[test]
    fn frontmatter_counts_toward_line_numbers_but_is_not_a_block() {
        assert_eq!(block_lines("---\ntitle: x\n---\n\n# Body\n"), [5]);
    }

    #[test]
    fn blocks_the_preview_draws_nothing_for_are_skipped() {
        let source = "<div>\nhtml\n</div>\n\n<!-- note -->\n\n[ref]: http://x\n\ntext\n";
        assert_eq!(block_lines(source), [9]);
    }

    #[test]
    fn a_paragraph_with_an_image_between_text_is_one_block() {
        assert_eq!(block_lines("a ![i](x.png) b\n\nnext\n"), [1, 3]);
    }

    #[test]
    fn a_list_straight_after_a_paragraph_is_its_own_block() {
        assert_eq!(block_lines("intro\n- a\n"), [1, 2]);
    }
}
