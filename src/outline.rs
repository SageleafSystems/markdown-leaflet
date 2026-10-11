/// A heading pulled out of the source for the outline sidebar, with its
/// approximate position in the document (0.0 = top, 1.0 = bottom) measured
/// by byte offset. Good enough to snap a scrollable to; not pixel-exact.
pub struct OutlineEntry {
    pub level: u8,
    pub title: String,
    pub position: f32,
}

pub fn extract_outline(markdown: &str) -> Vec<OutlineEntry> {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

    let total_len = markdown.len().max(1) as f32;
    let mut outline = Vec::new();
    let mut current: Option<(HeadingLevel, String, usize)> = None;

    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current = Some((level, String::new(), range.start));
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, title, _)) = &mut current {
                    title.push_str(&t);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, title, start)) = current.take() {
                    outline.push(OutlineEntry {
                        level: heading_depth(level),
                        title,
                        position: start as f32 / total_len,
                    });
                }
            }
            _ => {}
        }
    }

    outline
}

fn heading_depth(level: pulldown_cmark::HeadingLevel) -> u8 {
    match level {
        pulldown_cmark::HeadingLevel::H1 => 1,
        pulldown_cmark::HeadingLevel::H2 => 2,
        pulldown_cmark::HeadingLevel::H3 => 3,
        pulldown_cmark::HeadingLevel::H4 => 4,
        pulldown_cmark::HeadingLevel::H5 => 5,
        pulldown_cmark::HeadingLevel::H6 => 6,
    }
}
