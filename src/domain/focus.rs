// SPDX-License-Identifier: GPL-3.0-or-later
//! Tab-focus targets: the document's headings, images, and inline links, in render order, for
//! keyboard navigation through the preview (issue #116, normal mode only — the source editor, a
//! dialog, a menu, and the Find bar all own the keyboard ahead of this). Kept independent of the
//! rest of the app beyond `markdown::Item`, so the cycling math is cheap to test without a
//! document or a window.
//!
//! Scope: headings and images are each one stop, matching how they're already addressed as
//! whole items elsewhere (`find.matches`, `document-find-{item_index}`). A link is not a
//! top-level item — it's an inline span inside a paragraph, list item, quote, or table cell — so
//! it's addressed instead as the `nth` link found while walking that item's text in order
//! (issue #118). A run of spans sharing the same link (e.g. a link with bold text inside it)
//! counts as a single stop, matching how a reader sees it as one link.

use iced::widget::markdown;
use iced::widget::text::Span;

/// A Tab-focusable location in the document, in the order `targets` lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The heading or image at this `markdown::Item` index — rings the whole item.
    Item(usize),
    /// The `nth` link (0-based) found walking the item at this index, including through any
    /// nested list/quote/table structure — rings just that link's text span.
    Link { item: usize, nth: usize },
}

/// A style to read link spans with; only `Span::link` is ever read back, so which style is
/// irrelevant to the result — any one lets `markdown::Text::spans` hand back its spans.
fn probe_style() -> markdown::Style {
    markdown::Style::from_palette(iced::theme::Palette::LIGHT)
}

/// Groups `spans` into contiguous runs that share the same link, returning each run's `Uri` once,
/// in order. A link whose text crosses a formatting boundary (e.g. bold mid-link) stays one run.
fn link_runs(spans: &[Span<'static, markdown::Uri>]) -> Vec<markdown::Uri> {
    let mut runs = Vec::new();
    let mut in_run = false;
    for span in spans {
        match &span.link {
            Some(uri) if in_run && runs.last() == Some(uri) => {}
            Some(uri) => {
                runs.push(uri.clone());
                in_run = true;
            }
            None => in_run = false,
        }
    }
    runs
}

/// Every link `item` contains, in reading order, recursing into a list's bullets, a quote's
/// items, and a table's cells. Headings and images are walked too (for the rare case of a link
/// nested inside one inside a list or quote), but at the top level they are `Target::Item`s
/// instead, so `targets` never calls this on them directly.
fn link_uris(item: &markdown::Item) -> Vec<markdown::Uri> {
    let style = probe_style();
    match item {
        markdown::Item::Heading(_, text) | markdown::Item::Paragraph(text) => {
            link_runs(&text.spans(style))
        }
        markdown::Item::Image { alt, .. } => link_runs(&alt.spans(style)),
        markdown::Item::List { bullets, .. } => bullets
            .iter()
            .flat_map(|bullet| {
                let items = match bullet {
                    markdown::Bullet::Point { items } | markdown::Bullet::Task { items, .. } => {
                        items
                    }
                };
                items.iter().flat_map(link_uris)
            })
            .collect(),
        markdown::Item::Quote(items) => items.iter().flat_map(link_uris).collect(),
        // `Row`'s cells are private to `iced_widget` with no accessor, so a table's links
        // aren't reachable from here; out of scope for issue #118 (its fixture has none).
        markdown::Item::Table { .. } | markdown::Item::CodeBlock { .. } | markdown::Item::Rule => {
            Vec::new()
        }
    }
}

/// Every Tab-focusable target in `items`, in document order: a heading or image is one `Item`
/// target; any links inside a non-heading, non-image item (a paragraph, list, quote, or table)
/// are `Link` targets, `nth` counting up from 0 within that item.
pub fn targets(items: &[markdown::Item]) -> Vec<Target> {
    items
        .iter()
        .enumerate()
        .flat_map(|(index, item)| {
            if matches!(
                item,
                markdown::Item::Heading(..) | markdown::Item::Image { .. }
            ) {
                vec![Target::Item(index)]
            } else {
                (0..link_uris(item).len())
                    .map(|nth| Target::Link { item: index, nth })
                    .collect()
            }
        })
        .collect()
}

/// The `Uri` of the `nth` link inside `items[item]`, if both exist — what activating a focused
/// `Target::Link` (Enter/Space, issue #118) opens, the same link `targets` counted it as.
pub fn link_uri_at(items: &[markdown::Item], item: usize, nth: usize) -> Option<markdown::Uri> {
    link_uris(items.get(item)?).into_iter().nth(nth)
}

/// The next target to focus, out of `len` targets, wrapping back to the first; `None` with no
/// targets to focus.
pub fn next(current: Option<usize>, len: usize) -> Option<usize> {
    (len > 0).then(|| match current {
        Some(index) if index + 1 < len => index + 1,
        _ => 0,
    })
}

/// The previous target to focus, out of `len` targets, wrapping back to the last; `None` with
/// no targets to focus.
pub fn previous(current: Option<usize>, len: usize) -> Option<usize> {
    (len > 0).then(|| match current {
        Some(0) | None => len - 1,
        Some(index) => index - 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_lists_headings_and_images_in_document_order() {
        let items: Vec<_> =
            markdown::parse("# Title\n\nSome text.\n\n![alt](a.png)\n\n## Second\n\n![alt](b.png)")
                .collect();
        // Heading, Paragraph(no link), Image, Heading, Image -> Item(0), Item(2), Item(3), Item(4).
        assert_eq!(
            targets(&items),
            vec![
                Target::Item(0),
                Target::Item(2),
                Target::Item(3),
                Target::Item(4)
            ]
        );
    }

    #[test]
    fn targets_is_empty_for_a_document_with_neither() {
        let items: Vec<_> = markdown::parse("Just a paragraph, nothing else.").collect();
        assert!(targets(&items).is_empty());
    }

    #[test]
    fn a_link_in_a_paragraph_between_two_headings_comes_between_them_in_order() {
        let items: Vec<_> =
            markdown::parse("# One\n\nSee [a link](a.md) for more.\n\n## Two").collect();
        // Heading(0), Paragraph(1) with one link, Heading(2).
        assert_eq!(
            targets(&items),
            vec![
                Target::Item(0),
                Target::Link { item: 1, nth: 0 },
                Target::Item(2)
            ]
        );
    }

    #[test]
    fn several_links_in_one_paragraph_are_separate_targets_in_text_order() {
        let items: Vec<_> = markdown::parse("[one](a.md) and [two](b.md)").collect();
        assert_eq!(
            targets(&items),
            vec![
                Target::Link { item: 0, nth: 0 },
                Target::Link { item: 0, nth: 1 }
            ]
        );
        assert_eq!(link_uri_at(&items, 0, 0).as_deref(), Some("a.md"));
        assert_eq!(link_uri_at(&items, 0, 1).as_deref(), Some("b.md"));
    }

    #[test]
    fn links_inside_a_list_are_targets_in_document_order() {
        let items: Vec<_> =
            markdown::parse("# Links\n\n- [first](a.md): one\n- [second](b.md): two\n\n## After")
                .collect();
        assert_eq!(
            targets(&items),
            vec![
                Target::Item(0),
                Target::Link { item: 1, nth: 0 },
                Target::Link { item: 1, nth: 1 },
                Target::Item(2)
            ]
        );
        assert_eq!(link_uri_at(&items, 1, 0).as_deref(), Some("a.md"));
        assert_eq!(link_uri_at(&items, 1, 1).as_deref(), Some("b.md"));
    }

    #[test]
    fn a_link_with_formatting_inside_it_still_counts_as_one_target() {
        let items: Vec<_> = markdown::parse("[**bold** link](a.md) then text").collect();
        assert_eq!(targets(&items), vec![Target::Link { item: 0, nth: 0 }]);
    }

    #[test]
    fn link_uri_at_is_none_out_of_range() {
        let items: Vec<_> = markdown::parse("[one](a.md)").collect();
        assert_eq!(link_uri_at(&items, 0, 1), None);
        assert_eq!(link_uri_at(&items, 5, 0), None);
    }

    #[test]
    fn next_starts_at_the_first_target_with_nothing_focused() {
        assert_eq!(next(None, 3), Some(0));
    }

    #[test]
    fn next_advances_and_wraps_to_the_first() {
        assert_eq!(next(Some(0), 3), Some(1));
        assert_eq!(next(Some(1), 3), Some(2));
        assert_eq!(next(Some(2), 3), Some(0));
    }

    #[test]
    fn previous_starts_at_the_last_target_with_nothing_focused() {
        assert_eq!(previous(None, 3), Some(2));
    }

    #[test]
    fn previous_retreats_and_wraps_to_the_last() {
        assert_eq!(previous(Some(2), 3), Some(1));
        assert_eq!(previous(Some(1), 3), Some(0));
        assert_eq!(previous(Some(0), 3), Some(2));
    }

    #[test]
    fn a_single_target_always_stays_on_itself() {
        assert_eq!(next(Some(0), 1), Some(0));
        assert_eq!(previous(Some(0), 1), Some(0));
        assert_eq!(next(None, 1), Some(0));
        assert_eq!(previous(None, 1), Some(0));
    }

    #[test]
    fn an_empty_document_has_nothing_to_focus() {
        assert_eq!(next(None, 0), None);
        assert_eq!(previous(None, 0), None);
        assert_eq!(next(Some(0), 0), None);
    }
}
