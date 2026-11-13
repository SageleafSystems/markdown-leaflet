// SPDX-License-Identifier: GPL-3.0-or-later
//! Width arithmetic for gutters: limits, chrome overhead, and what still fits. Gaps come from
//! the spacing scale in [`super::spacing`].

use super::spacing::{HALF, UNIT, units};

pub const MIN_WIDTH: f32 = 180.0;
pub const MAX_WIDTH: f32 = 480.0;
pub const MIN_PREVIEW_WIDTH: f32 = 420.0;
/// The recessed gap around a gutter card.
pub const WELL_MARGIN: f32 = UNIT;
/// The full-height resize target laid over a gutter card's inner edge. It costs no layout width.
pub const TARGET_WIDTH: f32 = UNIT;
/// Space left uncovered beside an overlay gutter.
pub const OVERLAY_MARGIN: f32 = units(2.5);
/// Space between the window or a gutter card and the preview's text.
pub const TEXT_INSET: f32 = UNIT + HALF;
/// Space kept at the preview text's right edge, clear of its scrollbar.
pub const SCROLLBAR_CLEARANCE: f32 = units(2.0);
/// Horizontal space between the window or gutters and the preview's text: the 12 px text inset
/// on the left and the 16 px beside the scrollbar on the right.
pub const PREVIEW_PADDING: f32 = TEXT_INSET + SCROLLBAR_CLEARANCE;

/// Space kept between the preview's scrollbar and a docked right gutter's card. It comes out of
/// the preview pane, so it narrows the text column but not the gutter-fit rules.
pub const RIGHT_GAP: f32 = UNIT;

/// Layout width a docked gutter takes beyond its card: the recessed well margin on its outer side.
pub fn gutter_overhead() -> f32 {
    WELL_MARGIN
}

/// Whether two docked gutters leave the preview its minimum width, in a window
/// that allows two gutters at all.
pub fn both_fit(two_gutters_allowed: bool, window: f32, left: f32, right: f32) -> bool {
    two_gutters_allowed && window >= left + right + 2.0 * gutter_overhead() + MIN_PREVIEW_WIDTH
}

/// The widest a docked gutter may be; `other` is the second docked gutter's width.
pub fn feasible_max(window: f32, other: Option<f32>) -> f32 {
    let overhead = if other.is_some() { 2.0 } else { 1.0 } * gutter_overhead();
    (window - MIN_PREVIEW_WIDTH - overhead - other.unwrap_or(0.0)).min(MAX_WIDTH)
}

/// A stored width limited to `max` but never below [`MIN_WIDTH`].
pub fn effective_width(stored: f32, max: f32) -> f32 {
    stored.clamp(MIN_WIDTH, max.max(MIN_WIDTH))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_and_two_gutter_budget() {
        let max = feasible_max(1120.0, Some(260.0));
        assert_eq!(max, 424.0);
        assert!(both_fit(true, 1120.0, 260.0, 424.0));
        assert!(!both_fit(true, 1120.0, 260.0, 440.0));
        assert!(!both_fit(false, 1400.0, 260.0, 220.0));
        assert_eq!(feasible_max(900.0, None), 472.0);
    }

    #[test]
    fn effective_width_never_drops_below_the_minimum() {
        assert_eq!(effective_width(300.0, 250.0), 250.0);
        assert_eq!(effective_width(300.0, 100.0), MIN_WIDTH);
        assert_eq!(effective_width(100.0, 480.0), MIN_WIDTH);
        assert_eq!(effective_width(260.0, 480.0), 260.0);
    }
}
