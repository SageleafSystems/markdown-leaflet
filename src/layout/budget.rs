// SPDX-License-Identifier: GPL-3.0-or-later
//! Width arithmetic for gutters: limits, chrome overhead, and what still fits.

pub const MIN_WIDTH: f32 = 180.0;
pub const MAX_WIDTH: f32 = 480.0;
pub const MIN_PREVIEW_WIDTH: f32 = 420.0;
/// The recessed gap around a gutter card.
pub const WELL_MARGIN: f32 = 10.0;
/// The full-height resize target beside a gutter card.
pub const TARGET_WIDTH: f32 = 20.0;
/// Space left uncovered beside an overlay gutter.
pub const OVERLAY_MARGIN: f32 = 20.0;

pub fn gutter_overhead() -> f32 {
    WELL_MARGIN + TARGET_WIDTH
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
        assert_eq!(max, 380.0);
        assert!(both_fit(true, 1120.0, 260.0, 380.0));
        assert!(!both_fit(true, 1120.0, 260.0, 400.0));
        assert!(!both_fit(false, 1400.0, 260.0, 220.0));
        assert_eq!(feasible_max(900.0, None), 450.0);
    }

    #[test]
    fn effective_width_never_drops_below_the_minimum() {
        assert_eq!(effective_width(300.0, 250.0), 250.0);
        assert_eq!(effective_width(300.0, 100.0), MIN_WIDTH);
        assert_eq!(effective_width(100.0, 480.0), MIN_WIDTH);
        assert_eq!(effective_width(260.0, 480.0), 260.0);
    }
}
