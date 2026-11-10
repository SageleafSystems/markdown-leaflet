// SPDX-License-Identifier: GPL-3.0-or-later
//! A tiny, hand-authored set of line icons (one consistent 1.75px stroke,
//! round joins) used by the toolbar and lists instead of emoji. Each is an
//! inline SVG string rendered through [`iced::widget::svg`](mod@iced::widget::svg), which lets a
//! single shape be recolored per call via [`svg::Style::color`] — so the
//! same handle serves both the light and dark palette.
use iced::widget::svg;
use iced::{Color, Element, Length};

const STROKE_HEAD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"##;

/// Sidebar-toggle glyph: an outlined panel with a divider near its
/// leading edge, echoing macOS's `sidebar.leading` symbol.
pub const SIDEBAR: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="9.5" y1="4" x2="9.5" y2="20"/>"#;

/// Trailing panel glyph for the right gutter reveal button.
pub const SIDEBAR_RIGHT: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="14.5" y1="4" x2="14.5" y2="20"/>"#;

/// Two short strokes for the gutter resize grip.
pub const RESIZE_GRIP: &str =
    r#"<line x1="9" y1="8" x2="9" y2="16"/><line x1="15" y1="8" x2="15" y2="16"/>"#;

/// A heading and indented lines for the Outline tab.
pub const OUTLINE: &str = r#"<line x1="4" y1="5" x2="20" y2="5"/><line x1="4" y1="10" x2="14" y2="10"/><line x1="7" y1="15" x2="20" y2="15"/><line x1="7" y1="20" x2="16" y2="20"/>"#;

/// Magnifying glass for the search field.
pub const SEARCH: &str =
    r#"<circle cx="10.2" cy="10.2" r="6.2"/><line x1="19.5" y1="19.5" x2="15" y2="15"/>"#;

/// Circled "i" for the inspector toggle.
pub const INFO: &str = r##"<circle cx="12" cy="12" r="9"/><line x1="12" y1="11" x2="12" y2="16.5"/><circle cx="12" cy="7.6" r="0.9" fill="#000" stroke="none"/>"##;

/// Square-with-arrow "share" glyph.
pub const SHARE: &str = r#"<path d="M5 13v4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-4"/><polyline points="8 7 12 3 16 7"/><line x1="12" y1="3" x2="12" y2="15"/>"#;

/// Pencil glyph for the "Open With" editor switcher.
pub const EDIT: &str =
    r#"<path d="M12 20h9"/><path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4Z"/>"#;

/// Page/file glyph for list rows (outline entries, file-list rows).
pub const FILE: &str = r#"<path d="M14 2.5H7a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z"/><polyline points="14 2.5 14 8 19.5 8"/>"#;

/// Folder and disclosure glyphs for the file tree.
pub const FOLDER: &str =
    r#"<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>"#;
pub const CHEVRON_RIGHT: &str = r#"<polyline points="9 6 15 12 9 18"/>"#;
pub const CHEVRON_DOWN: &str = r#"<polyline points="6 9 12 15 18 9"/>"#;
pub const CHEVRON_UP: &str = r#"<polyline points="6 15 12 9 18 15"/>"#;
pub const CLOSE: &str =
    r#"<line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/>"#;

/// Builds a themed, fixed-size icon element from one of the fragments above.
pub fn svg_icon<'a, Message: 'a>(fragment: &str, color: Color, size: f32) -> Element<'a, Message> {
    let markup = format!("{STROKE_HEAD}{fragment}</svg>");
    svg(svg::Handle::from_memory(markup.into_bytes()))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}
