// SPDX-License-Identifier: GPL-3.0-or-later
//! Width arithmetic for the folder tab strip (STORY-018.04, doc-008 variant A): each tab takes
//! an equal share of the strip's width, within a floor and a ceiling. Once the floor is hit the
//! tabs no longer fit and the strip scrolls instead of shrinking further (AC#5).

/// Narrowest a tab shrinks to before the strip scrolls rather than shrinking tabs any further.
pub const MIN_TAB_WIDTH: f32 = 120.0;
/// Widest a tab grows before it stops taking more of the strip's spare width.
pub const MAX_TAB_WIDTH: f32 = 210.0;
/// Height of the strip itself (doc-008: "about 36px").
pub const HEIGHT: f32 = 36.0;
/// Gap between tabs, and between the last tab and the add button.
pub const GAP: f32 = 2.0;
/// Padding around the strip's own content: top, sides. No bottom -- the strip's divider sits
/// flush with its own border instead.
pub const PAD: [f32; 2] = [5.0, 8.0];

/// Width given to each of `count` tabs so they share `available` width evenly, within
/// [`MIN_TAB_WIDTH`, `MAX_TAB_WIDTH`]. Callers never call this for an empty or single-tab strip
/// (the strip itself is hidden then, AC#1), but `count` is floored at 1 all the same so a stray
/// call never divides by zero.
pub fn tab_width(available: f32, count: usize) -> f32 {
    let count = count.max(1) as f32;
    (available / count).clamp(MIN_TAB_WIDTH, MAX_TAB_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_share_the_available_width_evenly_between_their_floor_and_ceiling() {
        assert_eq!(tab_width(300.0, 2), 150.0);
    }

    #[test]
    fn tabs_stop_growing_past_their_ceiling_once_there_is_room_to_spare() {
        assert_eq!(tab_width(1000.0, 2), MAX_TAB_WIDTH);
    }

    #[test]
    fn tabs_never_shrink_past_their_floor_however_little_room_there_is() {
        assert_eq!(tab_width(100.0, 2), MIN_TAB_WIDTH);
        assert_eq!(tab_width(0.0, 6), MIN_TAB_WIDTH);
    }

    #[test]
    fn a_single_tab_is_never_divided_by_a_count_of_zero() {
        assert_eq!(tab_width(300.0, 0), tab_width(300.0, 1));
    }
}
