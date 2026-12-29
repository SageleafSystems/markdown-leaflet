// SPDX-License-Identifier: GPL-3.0-or-later
//! A scrollable operation that keeps the highlighted navigation row -- or, along the other axis,
//! the active folder tab -- in view.

use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::{Id, Operation};

/// Id of the scrollable that holds the folder tree.
pub const NAV_SCROLL: &str = "nav-scroll";
/// Id carried by whichever row is currently highlighted.
pub const NAV_CURSOR: &str = "nav-cursor";
pub const RECENT_SCROLL: &str = "recent-scroll";
pub const RECENT_CURSOR: &str = "recent-cursor";
/// Id of the folder tab strip's horizontally-scrolling row (STORY-018.04 AC#5).
pub const FOLDER_TAB_SCROLL: &str = "folder-tab-scroll";
/// Id carried by the active tab.
pub const FOLDER_TAB_CURSOR: &str = "folder-tab-cursor";

/// Which side of the viewport [`RevealCursor`] measures: the nav list and Recent panel scroll
/// vertically; the folder tab strip (STORY-018.04) scrolls horizontally instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Axis {
    #[default]
    Vertical,
    Horizontal,
}

/// Finds the offset that brings the highlighted row (or tab) fully into view, if it is not
/// already.
#[derive(Default)]
pub struct RevealCursor {
    scroll_id: &'static str,
    cursor_id: &'static str,
    axis: Axis,
    /// Viewport length along `axis`, the content's origin, and the scrollable's current offset.
    viewport: Option<(f32, f32, f32)>,
    target: Option<f32>,
}

impl RevealCursor {
    pub fn new() -> Self {
        Self::for_ids(NAV_SCROLL, NAV_CURSOR)
    }

    pub fn for_ids(scroll_id: &'static str, cursor_id: &'static str) -> Self {
        Self {
            scroll_id,
            cursor_id,
            axis: Axis::Vertical,
            ..Self::default()
        }
    }

    /// Same as [`Self::for_ids`], but measures the horizontal axis -- the folder tab strip
    /// (STORY-018.04) scrolls sideways, not up and down.
    pub fn for_ids_horizontal(scroll_id: &'static str, cursor_id: &'static str) -> Self {
        Self {
            axis: Axis::Horizontal,
            ..Self::for_ids(scroll_id, cursor_id)
        }
    }
}

/// The offset that shows `top..bottom` inside a viewport, or `None` when it already fits.
pub fn offset_to_reveal(top: f32, bottom: f32, offset: f32, height: f32) -> Option<f32> {
    if top < offset {
        Some(top.max(0.0))
    } else if bottom > offset + height {
        Some((bottom - height).max(0.0))
    } else {
        None
    }
}

impl Operation<Option<f32>> for RevealCursor {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Option<f32>>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: iced::Rectangle,
        content_bounds: iced::Rectangle,
        translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&Id::new(self.scroll_id)) {
            self.viewport = Some(match self.axis {
                Axis::Vertical => (bounds.height, content_bounds.y, translation.y),
                Axis::Horizontal => (bounds.width, content_bounds.x, translation.x),
            });
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: iced::Rectangle) {
        if id != Some(&Id::new(self.cursor_id)) {
            return;
        }
        if let Some((length, origin, offset)) = self.viewport {
            let (start, span) = match self.axis {
                Axis::Vertical => (bounds.y, bounds.height),
                Axis::Horizontal => (bounds.x, bounds.width),
            };
            let near = start - origin;
            self.target = offset_to_reveal(near, near + span, offset, length);
        }
    }

    fn finish(&self) -> Outcome<Option<f32>> {
        Outcome::Some(self.target)
    }
}

#[cfg(test)]
mod tests {
    use super::offset_to_reveal;

    #[test]
    fn visible_row_needs_no_scroll() {
        assert_eq!(offset_to_reveal(40.0, 70.0, 0.0, 200.0), None);
    }

    #[test]
    fn row_below_the_viewport_scrolls_down_to_its_bottom_edge() {
        assert_eq!(offset_to_reveal(210.0, 240.0, 0.0, 200.0), Some(40.0));
    }

    #[test]
    fn row_above_the_viewport_scrolls_up_to_its_top_edge() {
        assert_eq!(offset_to_reveal(20.0, 50.0, 100.0, 200.0), Some(20.0));
    }
}
