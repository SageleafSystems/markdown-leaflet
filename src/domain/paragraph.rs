// SPDX-License-Identifier: GPL-3.0-or-later
//! Splits one markdown paragraph's raw source into text/image segments, with the link target
//! kept on a linked image. `iced::widget::markdown::parse` drains all pending inline spans into
//! an image's alt text and drops the link wrapper of `[![badge](img)](url)` (issue #29): rather
//! than patch its `Viewer` after the fact, this walks the paragraph's own `pulldown-cmark` events
//! directly, flushing pending text before each image starts.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// One run of plain text or one image within a paragraph, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Text(String),
    Image {
        url: String,
        alt: String,
        /// The link target, if the image is wrapped in `[![alt](img)](url)`.
        link: Option<String>,
    },
}

/// A short run of text beside images (e.g. a separator) still reads as a badge row rather than
/// mixed text.
const BADGE_TEXT_MAX_LEN: usize = 3;

/// How a paragraph's segments should be laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Exactly one image and no other content: a single block image.
    Image,
    /// Only images, and at most short connecting text: a wrapping row.
    Row,
    /// Text and images interleaved: stacked top to bottom (iced's `rich_text` can't embed a
    /// widget inline).
    Stacked,
}

/// How `segments` should be laid out. Never called with an empty slice (a paragraph with no
/// images never reaches this path).
pub fn layout(segments: &[Segment]) -> Layout {
    if let [Segment::Image { .. }] = segments {
        return Layout::Image;
    }
    let only_images_and_short_text = segments.iter().all(|segment| match segment {
        Segment::Image { .. } => true,
        Segment::Text(text) => text.trim().chars().count() <= BADGE_TEXT_MAX_LEN,
    });
    if only_images_and_short_text {
        Layout::Row
    } else {
        Layout::Stacked
    }
}

/// The top-level paragraphs of `markdown`, as raw source slices in document order — only at the
/// top level (not inside a list, quote, or table cell). `iced::widget::markdown::parse`
/// fragments a paragraph containing an image into separate sibling items (one `Item::Paragraph`
/// or `Item::Image` per run around each image), all from one source paragraph here; the caller
/// pairs each such run of sibling items with the next source paragraph in this list.
pub fn top_level_paragraph_sources(markdown: &str) -> Vec<String> {
    let parser = Parser::new_ext(markdown, parser_options()).into_offset_iter();
    let mut sources = Vec::new();
    let mut depth = 0usize;
    for (event, range) in parser {
        match event {
            Event::Start(Tag::Paragraph) if depth == 0 => {
                sources.push(markdown[range].to_string());
            }
            Event::Start(Tag::List(_) | Tag::BlockQuote(_) | Tag::Table(_)) => depth += 1,
            Event::End(TagEnd::List(_) | TagEnd::BlockQuote(_) | TagEnd::Table) => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    sources
}

/// Splits one paragraph's raw markdown `source` into segments, in order. Returns `None` when the
/// paragraph has no image at all, so the caller can fall back to `iced`'s own rendering.
pub fn segments(source: &str) -> Option<Vec<Segment>> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut link: Option<String> = None;
    let mut image: Option<(String, String)> = None;
    let mut has_image = false;
    for event in Parser::new_ext(source, parser_options()) {
        match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                if !text.is_empty() {
                    out.push(Segment::Text(std::mem::take(&mut text)));
                }
                image = Some((dest_url.into_string(), String::new()));
                has_image = true;
            }
            Event::End(TagEnd::Image) => {
                if let Some((url, alt)) = image.take() {
                    out.push(Segment::Image {
                        url,
                        alt,
                        link: link.clone(),
                    });
                }
            }
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.into_string()),
            Event::End(TagEnd::Link) => link = None,
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, alt)) = image.as_mut() {
                    alt.push_str(&t);
                } else {
                    text.push_str(&t);
                }
            }
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    if !text.is_empty() {
        out.push(Segment::Text(text));
    }
    has_image.then_some(out)
}

fn parser_options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_text_around_an_image_instead_of_swallowing_it_into_alt() {
        let got = segments("Hello ![x](y.png) world").unwrap();
        assert_eq!(
            got,
            vec![
                Segment::Text("Hello ".into()),
                Segment::Image {
                    url: "y.png".into(),
                    alt: "x".into(),
                    link: None,
                },
                Segment::Text(" world".into()),
            ]
        );
        assert_eq!(layout(&got), Layout::Stacked);
    }

    #[test]
    fn an_image_only_paragraph_is_a_single_block_image() {
        let got = segments("![x](y.png)").unwrap();
        assert_eq!(
            got,
            vec![Segment::Image {
                url: "y.png".into(),
                alt: "x".into(),
                link: None,
            }]
        );
        assert_eq!(layout(&got), Layout::Image);
    }

    #[test]
    fn a_linked_image_keeps_its_link_target() {
        let got = segments("[![badge](img.png)](https://example.com)").unwrap();
        assert_eq!(
            got,
            vec![Segment::Image {
                url: "img.png".into(),
                alt: "badge".into(),
                link: Some("https://example.com".into()),
            }]
        );
    }

    #[test]
    fn a_row_of_badges_with_separators_is_a_row_not_stacked() {
        let got = segments("[![a](a.png)](u1) [![b](b.png)](u2)").unwrap();
        assert_eq!(layout(&got), Layout::Row);
    }

    #[test]
    fn a_paragraph_with_no_image_has_no_segments() {
        assert_eq!(segments("Just text, no pictures."), None);
    }

    #[test]
    fn top_level_sources_skip_paragraphs_inside_lists_and_quotes() {
        let doc = "![top](a.png)\n\n- ![nested](b.png)\n\n> ![quoted](c.png)\n\nHello ![d](d.png).";
        let sources = top_level_paragraph_sources(doc);
        assert_eq!(sources.len(), 2);
        assert!(sources[0].contains("a.png"));
        assert!(sources[1].contains("d.png"));
    }
}
