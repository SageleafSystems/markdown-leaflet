// SPDX-License-Identifier: GPL-3.0-or-later
//! Width rules for the two side-by-side gutter dividers.

pub const MIN_WIDTH: f32 = 180.0;
pub const MAX_WIDTH: f32 = 480.0;
pub const LEFT_DEFAULT: f32 = 260.0;
pub const RIGHT_DEFAULT: f32 = 220.0;
pub const WELL_MARGIN: f32 = 10.0;
pub const TARGET_WIDTH: f32 = 20.0;
pub const MIN_PREVIEW_WIDTH: f32 = 420.0;
pub const TWO_GUTTER_THRESHOLD: f32 = 1120.0;
pub const OVERLAY_THRESHOLD: f32 = 720.0;
const SNAP_RADIUS: f32 = 14.0;
const ANCHORS: [f32; 6] = [180.0, 220.0, 260.0, 320.0, 400.0, 480.0];

pub fn gutter_overhead() -> f32 {
    WELL_MARGIN + TARGET_WIDTH
}

pub fn both_fit(window: f32, left: f32, right: f32) -> bool {
    window >= TWO_GUTTER_THRESHOLD
        && window >= left + right + 2.0 * gutter_overhead() + MIN_PREVIEW_WIDTH
}

pub fn feasible_max(window: f32, other: Option<f32>) -> f32 {
    let overhead = if other.is_some() { 2.0 } else { 1.0 } * gutter_overhead();
    (window - MIN_PREVIEW_WIDTH - overhead - other.unwrap_or(0.0)).min(MAX_WIDTH)
}

pub fn drag_width(initial: f32, origin_x: f32, cursor_x: f32, direction: f32, max: f32) -> f32 {
    (initial + direction * (cursor_x - origin_x)).clamp(MIN_WIDTH, max.max(MIN_WIDTH))
}

pub fn settle(width: f32, max: f32) -> f32 {
    let width = width.clamp(MIN_WIDTH, max.max(MIN_WIDTH));
    ANCHORS
        .into_iter()
        .filter(|anchor| *anchor <= max && (*anchor - width).abs() <= SNAP_RADIUS)
        .min_by(|a, b| {
            (a - width)
                .abs()
                .total_cmp(&(b - width).abs())
                .then_with(|| a.total_cmp(b))
        })
        .unwrap_or(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_and_free_widths() {
        assert_eq!(settle(252.0, MAX_WIDTH), 260.0);
        assert_eq!(settle(228.0, MAX_WIDTH), 220.0);
        assert_eq!(settle(240.0, MAX_WIDTH), 240.0);
        assert_eq!(settle(350.0, MAX_WIDTH), 350.0);
    }

    #[test]
    fn drag_direction_and_bounds() {
        assert_eq!(drag_width(260.0, 500.0, 530.0, 1.0, 480.0), 290.0);
        assert_eq!(drag_width(220.0, 500.0, 470.0, -1.0, 480.0), 250.0);
        assert_eq!(drag_width(260.0, 500.0, 0.0, 1.0, 480.0), 180.0);
        assert_eq!(drag_width(260.0, 500.0, 1000.0, 1.0, 480.0), 480.0);
        assert_eq!(drag_width(260.0, 500.0, 500.0, 1.0, 480.0), 260.0);
    }

    #[test]
    fn preview_and_two_gutter_budget() {
        let max = feasible_max(1120.0, Some(260.0));
        assert_eq!(max, 380.0);
        assert_eq!(settle(380.0, max), 380.0); // 400 would collapse the preview
        assert!(both_fit(1120.0, 260.0, 380.0));
        assert!(!both_fit(1120.0, 260.0, 400.0));
        assert_eq!(feasible_max(900.0, None), 450.0);
    }
}
