// SPDX-License-Identifier: GPL-3.0-or-later
//! A tiny, hand-authored set of line icons (one consistent 1.75px stroke, round joins, except
//! the git-status gutter's bolder 2.25px -- see [`svg_icon_bold`]) used by the toolbar and lists
//! instead of emoji. Each is an
//! inline SVG string rendered through [`iced::widget::svg`](mod@iced::widget::svg), which lets a
//! single shape be recolored per call via [`svg::Style::color`] — so the
//! same handle serves both the light and dark palette.
use iced::widget::svg;
use iced::{Color, Element, Length};

fn stroke_head(stroke_width: f32) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="{stroke_width}" stroke-linecap="round" stroke-linejoin="round">"##
    )
}

/// Sidebar-toggle glyph: an outlined panel with a divider near its
/// leading edge, echoing macOS's `sidebar.leading` symbol.
pub const SIDEBAR: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="9.5" y1="4" x2="9.5" y2="20"/>"#;

/// Trailing panel glyph for the right gutter reveal button.
pub const SIDEBAR_RIGHT: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="14.5" y1="4" x2="14.5" y2="20"/>"#;

/// A heading and indented lines for the Outline tab.
pub const OUTLINE: &str = r#"<line x1="4" y1="5" x2="20" y2="5"/><line x1="4" y1="10" x2="14" y2="10"/><line x1="7" y1="15" x2="20" y2="15"/><line x1="7" y1="20" x2="16" y2="20"/>"#;

/// Magnifying glass for the search field.
pub const SEARCH: &str =
    r#"<circle cx="10.2" cy="10.2" r="6.2"/><line x1="19.5" y1="19.5" x2="15" y2="15"/>"#;

/// Circled "i" for the inspector toggle.
pub const INFO: &str = r##"<circle cx="12" cy="12" r="9"/><line x1="12" y1="11" x2="12" y2="16.5"/><circle cx="12" cy="7.6" r="0.9" fill="#000" stroke="none"/>"##;

/// Triangle exclamation, for the footer's frontmatter-parse-error note.
pub const WARNING: &str = r##"<path d="M12 3.5 21.5 20H2.5Z"/><line x1="12" y1="9.5" x2="12" y2="14.5"/><circle cx="12" cy="17.2" r="0.9" fill="#000" stroke="none"/>"##;

/// Circled checkmark, for a success toast (issue #126).
pub const SUCCESS: &str =
    r#"<circle cx="12" cy="12" r="9"/><polyline points="8 12.5 11 15.5 16.5 9"/>"#;

/// Pencil glyph for the document-actions (edit) button.
pub const EDIT: &str =
    r#"<path d="M12 20h9"/><path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4Z"/>"#;

/// Floppy-disk glyph for the Save control (issue #84).
pub const SAVE: &str = r#"<path d="M5 4h11l3 3v13H5Z"/><path d="M8 4v5h8V4"/><rect x="8" y="14" width="8" height="6"/>"#;

/// Counter-clockwise curved arrow for Undo (issue #84).
pub const UNDO: &str = r#"<polyline points="9 7 4 12 9 17"/><path d="M4 12h9a7 7 0 1 1 0 14h-2"/>"#;

/// Clockwise curved arrow for Redo (issue #84), mirroring `UNDO`.
pub const REDO: &str =
    r#"<polyline points="15 7 20 12 15 17"/><path d="M20 12h-9a7 7 0 1 0 0 14h2"/>"#;

/// Page/file glyph for list rows (outline entries, file-list rows).
pub const FILE: &str = r#"<path d="M14 2.5H7a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z"/><polyline points="14 2.5 14 8 19.5 8"/>"#;

/// Folder and disclosure glyphs for the file tree.
pub const FOLDER: &str =
    r#"<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>"#;
/// Clock face with its sweep drawn as a counter-clockwise arrow, for the Recent tab in the left
/// gutter: a clock face reads as "time", but the backward arrow is what reads as "recent" rather
/// than, say, a timer or an alarm.
pub const RECENT: &str = r#"<circle cx="12" cy="12" r="9"/><path d="M12 6.5a5.5 5.5 0 1 0 4.1 1.85"/><polyline points="17.2 4.8 16.9 8.6 13.1 8"/>"#;

/// A capital T on a baseline, for the preview font menu.
pub const FONT: &str = r#"<polyline points="5 8 5 5 19 5 19 8"/><line x1="12" y1="5" x2="12" y2="19"/><line x1="9" y1="19" x2="15" y2="19"/>"#;

/// A page outline with a bar and a viewport box beside it, for the minimap toggle.
pub const MINIMAP: &str = r##"<rect x="3" y="4" width="18" height="16" rx="2"/><line x1="15" y1="4" x2="15" y2="20"/><line x1="6" y1="9" x2="12" y2="9"/><line x1="6" y1="13" x2="11" y2="13"/><rect x="17" y="8" width="2" height="5" fill="#000" stroke="none"/>"##;

/// A circle half filled, for the theme cycle button.
pub const THEME: &str =
    r##"<circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 1 0 18Z" fill="#000"/>"##;

/// A small filled corner triangle, marking a button whose right-click opens a dropdown.
pub const CORNER_MARK: &str = r##"<path d="M22 8V22H8Z" fill="#000" stroke="none"/>"##;

pub const CHEVRON_LEFT: &str = r#"<polyline points="15 6 9 12 15 18"/>"#;
pub const CHEVRON_RIGHT: &str = r#"<polyline points="9 6 15 12 9 18"/>"#;
pub const CHEVRON_DOWN: &str = r#"<polyline points="6 9 12 15 18 9"/>"#;
pub const CHEVRON_UP: &str = r#"<polyline points="6 15 12 9 18 15"/>"#;
pub const CLOSE: &str =
    r#"<line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/>"#;

/// A plus, for the nav header's New button.
pub const ADD: &str =
    r#"<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>"#;

/// Two overlapping sheets, for Copy.
pub const COPY: &str =
    r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a2 2 0 0 1 2-2h8"/>"#;

/// A dashed frame with a check corner, for Select All.
pub const SELECT_ALL: &str = r#"<rect x="4" y="4" width="16" height="16" rx="2" stroke-dasharray="3 3"/><polyline points="8.5 12.5 11 15 15.5 9.5"/>"#;

/// Box with an arrow leaving its corner, for Open Link.
pub const EXTERNAL: &str = r#"<path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/>"#;

/// Two chain links, for Copy Link Address.
pub const LINK: &str = r#"<path d="M10 14a4.5 4.5 0 0 0 6.4 0l3-3a4.5 4.5 0 0 0-6.4-6.4l-1 1"/><path d="M14 10a4.5 4.5 0 0 0-6.4 0l-3 3a4.5 4.5 0 0 0 6.4 6.4l1-1"/>"#;

/// Picture frame with a sun and hills, for Open Image.
pub const IMAGE: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><circle cx="8.5" cy="9.5" r="1.5"/><polyline points="21 16 15.5 11 6 20"/>"#;

/// Angle brackets, for Copy Markdown Source.
pub const CODE: &str = r#"<polyline points="8 7 3 12 8 17"/><polyline points="16 7 21 12 16 17"/>"#;

/// A split rectangle with a center divider and a short mark on each half, for the toolbar's Diff
/// toggle (STORY-078) -- same "panel + divider" shape as [`SIDEBAR`], read as "compare" rather
/// than a plain page.
pub const DIFF: &str = r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="12" y1="4" x2="12" y2="20"/><line x1="6.3" y1="9" x2="9" y2="9"/><line x1="15" y1="15" x2="17.7" y2="15"/>"#;

/// Two curved arrows chasing each other, for Reload Image / Reload All Images.
pub const REFRESH: &str = r#"<path d="M4 12a8 8 0 0 1 14-5.2L20 9"/><polyline points="20 4 20 9 15 9"/><path d="M20 12a8 8 0 0 1-14 5.2L4 15"/><polyline points="4 20 4 15 9 15"/>"#;

/// Builds a themed, fixed-size icon element from one of the fragments above.
pub fn svg_icon<'a, Message: 'a>(fragment: &str, color: Color, size: f32) -> Element<'a, Message> {
    sized_svg_icon(fragment, color, size, 1.75)
}

/// Like [`svg_icon`], but with the bolder 2.25 stroke the git-status gutter's icons use
/// (STORY-077): at the gutter's small 13px size the app-wide 1.75 stroke reads too thin, per the
/// approved mock (`design/prototypes/git-status-nav/index.html`'s own dedicated stroke-width for
/// gutter icons).
pub fn svg_icon_bold<'a, Message: 'a>(
    fragment: &str,
    color: Color,
    size: f32,
) -> Element<'a, Message> {
    sized_svg_icon(fragment, color, size, 2.25)
}

fn sized_svg_icon<'a, Message: 'a>(
    fragment: &str,
    color: Color,
    size: f32,
    stroke_width: f32,
) -> Element<'a, Message> {
    let markup = format!("{}{fragment}</svg>", stroke_head(stroke_width));
    svg(svg::Handle::from_memory(markup.into_bytes()))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

/// A trash can, for moving a file to the Trash.
pub const TRASH: &str = r#"<polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><line x1="10" y1="11" x2="10" y2="17"/><line x1="14" y1="11" x2="14" y2="17"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/>"#;

/// A funnel, for the excluded file/folder patterns dialog (issue #125).
pub const FILTER: &str = r#"<path d="M4 5h16l-6 7.5V18l-4 2v-7.5Z"/>"#;

/// A branch glyph for the git status footer (issue #77): a trunk node, a branch node, and the
/// curve joining them, echoing the familiar VCS branch-and-fork icon.
pub const GIT_BRANCH: &str = r#"<circle cx="6.5" cy="6" r="2.2"/><circle cx="6.5" cy="18" r="2.2"/><circle cx="17" cy="11" r="2.2"/><line x1="6.5" y1="8.2" x2="6.5" y2="15.8"/><path d="M6.5 8.2a6 6 0 0 0 6 5.8h2.3"/>"#;

/// A thin upward arrow, for the git footer's "commits ahead of upstream" count.
pub const ARROW_UP: &str =
    r#"<line x1="12" y1="19" x2="12" y2="5"/><polyline points="6 11 12 5 18 11"/>"#;

/// A thin downward arrow, for the git footer's "commits behind upstream" count.
pub const ARROW_DOWN: &str =
    r#"<line x1="12" y1="5" x2="12" y2="19"/><polyline points="6 13 12 19 18 13"/>"#;

/// A line with an arrowhead, for a renamed file in the file nav's per-file git gutter
/// (STORY-077). `EDIT` (pencil), `ADD` (plus) and `WARNING` (triangle) double as the gutter's
/// modified/added and conflicted glyphs; only renamed/deleted/untracked need their own.
pub const GIT_RENAMED: &str =
    r#"<line x1="4" y1="12" x2="20" y2="12"/><polyline points="13 5 20 12 13 19"/>"#;

/// A minus, for a deleted file in the file nav's per-file git gutter (STORY-077).
pub const GIT_DELETED: &str = r#"<line x1="5" y1="12" x2="19" y2="12"/>"#;

/// A question mark, for an untracked file in the file nav's per-file git gutter (STORY-077).
pub const GIT_UNTRACKED: &str = r##"<path d="M7 8a5 5 0 1 1 7.2 4.5c-1.4.7-2.2 1.7-2.2 3.5"/><circle cx="12" cy="20.5" r="1.3" fill="#000" stroke="none"/>"##;

/// A small filled dot, for a folder row's git-status rollup (STORY-077): unlike the file
/// gutter's per-kind icons, a folder only ever signals "something changed below," not what kind.
/// The mock draws this at a fixed 6px in a 14px slot, not scaled like the outlined icons above;
/// r="5.5" renders at that same ~6px when drawn at the gutter's 13px icon size.
pub const GIT_FOLDER_DOT: &str = r##"<circle cx="12" cy="12" r="5.5" fill="#000" stroke="none"/>"##;
