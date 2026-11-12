// SPDX-License-Identifier: GPL-3.0-or-later
//! Side-gutter state that does not depend on widgets: which side, the drag in
//! progress, and the fade of each divider's resize cue.

pub mod resize;

pub use crate::layout::GutterSide;

use crate::layout::PanelIntent;
use std::time::{Duration, Instant};

pub const FADE_DURATION: Duration = Duration::from_millis(130);
pub const FADE_FRAME: Duration = Duration::from_millis(16);

/// Which tab the right gutter shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightTab {
    Outline,
    Details,
}

/// Everything about the two side gutters: visibility, active side, widths,
/// the drag in progress, and the divider cues.
#[derive(Debug, Clone)]
pub struct GutterState {
    pub sidebar_visible: bool,
    pub inspector_visible: bool,
    pub right_tab: RightTab,
    /// The gutter that wins when both are open but only one fits.
    pub active: GutterSide,
    pub sidebar_width: f32,
    pub right_width: f32,
    pub drag: Option<ResizeDrag>,
    pub hovered: Option<GutterSide>,
    cues: [ResizeCue; 2],
}

impl Default for GutterState {
    fn default() -> Self {
        Self {
            sidebar_visible: true,
            inspector_visible: false,
            right_tab: RightTab::Outline,
            active: GutterSide::Left,
            sidebar_width: resize::LEFT_DEFAULT,
            right_width: resize::RIGHT_DEFAULT,
            drag: None,
            hovered: None,
            cues: [ResizeCue::default(); 2],
        }
    }
}

impl GutterState {
    /// What the user asked for, for the layout planner to resolve against the window.
    pub fn intent(&self) -> PanelIntent {
        PanelIntent {
            left_open: self.sidebar_visible,
            right_open: self.inspector_visible,
            active: self.active,
            left_width: self.sidebar_width,
            right_width: self.right_width,
        }
    }

    /// Opens `side` and makes it the gutter that wins when only one fits.
    pub fn reveal(&mut self, side: GutterSide) {
        match side {
            GutterSide::Left => self.sidebar_visible = true,
            GutterSide::Right => self.inspector_visible = true,
        }
        self.active = side;
    }

    pub fn close(&mut self, side: GutterSide) {
        match side {
            GutterSide::Left => self.sidebar_visible = false,
            GutterSide::Right => self.inspector_visible = false,
        }
    }

    pub fn set_width(&mut self, side: GutterSide, width: f32) {
        match side {
            GutterSide::Left => self.sidebar_width = width,
            GutterSide::Right => self.right_width = width,
        }
    }

    pub fn width(&self, side: GutterSide) -> f32 {
        match side {
            GutterSide::Left => self.sidebar_width,
            GutterSide::Right => self.right_width,
        }
    }

    pub fn cue_opacity(&self, side: GutterSide) -> f32 {
        self.cues[side.index()].opacity()
    }

    pub fn set_cue(&mut self, side: GutterSide, visible: bool) {
        self.cues[side.index()].set_visible(visible, Instant::now());
    }

    pub fn advance_cues(&mut self) {
        let now = Instant::now();
        for cue in &mut self.cues {
            cue.advance(now);
        }
    }

    pub fn is_animating(&self) -> bool {
        self.cues.iter().any(ResizeCue::is_animating)
    }
}

/// A divider drag: the pointer x and width captured on press.
#[derive(Debug, Clone, Copy)]
pub struct ResizeDrag {
    pub side: GutterSide,
    pub origin_x: f32,
    pub initial_width: f32,
    pub max_width: f32,
}

/// Animated opacity of a divider's line, grip, and edge highlight.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResizeCue {
    opacity: f32,
    transition: Option<Transition>,
}

#[derive(Debug, Clone, Copy)]
struct Transition {
    from: f32,
    to: f32,
    started: Instant,
}

impl ResizeCue {
    pub fn opacity(&self) -> f32 {
        self.opacity
    }

    pub fn is_animating(&self) -> bool {
        self.transition.is_some()
    }

    /// Starts fading toward visible or hidden; a no-op if already heading there.
    pub fn set_visible(&mut self, visible: bool, now: Instant) {
        let to = if visible { 1.0 } else { 0.0 };
        if self
            .transition
            .is_some_and(|transition| transition.to == to)
            || (self.transition.is_none() && self.opacity == to)
        {
            return;
        }
        self.transition = Some(Transition {
            from: self.opacity,
            to,
            started: now,
        });
    }

    pub fn advance(&mut self, now: Instant) {
        let Some(transition) = self.transition else {
            return;
        };
        let progress = (now
            .saturating_duration_since(transition.started)
            .as_secs_f32()
            / FADE_DURATION.as_secs_f32())
        .min(1.0);
        self.opacity = transition.from + (transition.to - transition.from) * progress * progress;
        if progress >= 1.0 {
            self.opacity = transition.to;
            self.transition = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cue_fades_in_and_settles() {
        let start = Instant::now();
        let mut cue = ResizeCue::default();
        cue.set_visible(true, start);
        assert!(cue.is_animating());
        cue.advance(start + FADE_DURATION / 2);
        assert!(cue.opacity() > 0.0 && cue.opacity() < 1.0);
        cue.advance(start + FADE_DURATION);
        assert_eq!(cue.opacity(), 1.0);
        assert!(!cue.is_animating());
    }

    #[test]
    fn gutter_state_starts_with_the_files_gutter_and_reports_animation() {
        let mut gutters = GutterState::default();
        assert!(gutters.sidebar_visible && !gutters.inspector_visible);
        assert_eq!(gutters.active, GutterSide::Left);
        assert!(!gutters.is_animating());
        gutters.set_cue(GutterSide::Right, true);
        assert!(gutters.is_animating());
        assert_eq!(gutters.cue_opacity(GutterSide::Left), 0.0);
    }

    #[test]
    fn reveal_opens_a_side_and_makes_it_active() {
        let mut gutters = GutterState::default();
        gutters.reveal(GutterSide::Right);
        assert!(gutters.inspector_visible && gutters.sidebar_visible);
        assert_eq!(gutters.active, GutterSide::Right);
        assert_eq!(gutters.intent().active, GutterSide::Right);
    }

    #[test]
    fn cue_ignores_a_redundant_target() {
        let start = Instant::now();
        let mut cue = ResizeCue::default();
        cue.set_visible(false, start);
        assert!(!cue.is_animating());
        cue.set_visible(true, start);
        let first = cue.transition.map(|t| t.started);
        cue.set_visible(true, start + FADE_FRAME);
        assert_eq!(cue.transition.map(|t| t.started), first);
    }
}
