// SPDX-License-Identifier: GPL-3.0-or-later
//! The press-to-drag gesture for nav rows (STORY-074): a small movement threshold tells a plain
//! click from a drag starting, and `position_over` hit-testing — the same pattern
//! [`crate::ui::context_area::ContextArea`] already uses for right-click — finds the deepest
//! zone under the pointer as the current drop target, capturing the event so an ancestor zone
//! (a folder row sits inside the list's root/blank-area wrapper) does not also claim it.
//!
//! All the memory a drag needs (its source, the hovered target, the live drag-copy modifier)
//! lives in `NavState`, not here: every prop below is recomputed fresh from it each frame, so
//! this widget carries no state of its own between frames — except the live cursor position
//! (STORY-075), which the root wrapper tracks in its own widget-tree state so the drag-ghost
//! preview can follow the pointer every frame without a `Message` round trip, the same way
//! [`crate::ui::selection_area::SelectionArea`] tracks its own autoscroll speed.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector};

/// How far the pointer must move from its press position before a plain click becomes a drag.
pub(crate) const DRAG_THRESHOLD: f32 = 4.0;

/// How far the drag-ghost preview sits from the cursor, so it doesn't cover the pointer tip.
const GHOST_OFFSET: Vector = Vector::new(14.0, 14.0);

/// The root wrapper's own widget-tree state: the live cursor position while a drag is underway,
/// read fresh on every `CursorMoved` (STORY-075). Every [`NavDragZone`] carries this slot — a
/// row's is simply never read, since only the root builds a ghost overlay from it.
#[derive(Default)]
struct State {
    cursor_position: Option<Point>,
}

/// Wraps one nav row (file or folder), or the list's root/blank-area background.
pub(crate) struct NavDragZone<'a, Message> {
    content: Element<'a, Message>,
    /// The floating preview shown beside the cursor while dragging (STORY-075): a cheap, empty
    /// placeholder for a row (which never shows one), or the dragged item's icon-and-name panel
    /// for the root wrapper. Always present, never `Option`, so `children()`/`diff()` stay the
    /// same shape every frame regardless of whether a drag is actually underway.
    ghost: Element<'a, Message>,
    /// `Some` only for a draggable row; `None` for the root wrapper, which is a drop target but
    /// never a drag source.
    on_press_start: Option<Box<dyn Fn(Point) -> Message + 'a>>,
    /// Where this row's own press began, read back from `NavState::press`; only meaningful while
    /// `!dragging`, to detect the threshold.
    press_origin: Option<Point>,
    /// Fires once, from whichever row's `press_origin` crosses the threshold first.
    on_drag_start: Option<Message>,
    /// Published when this row's own press is released before crossing the threshold, so a
    /// plain click clears it — otherwise it would wrongly look like a press still outstanding
    /// and block every later row's own press from being recorded.
    on_press_end: Option<Message>,
    dragging: bool,
    /// Whether this zone is presently a legal drop target (a file row never is) — only read for
    /// the `Copy`/`Grab` cursor; `on_hover`/`on_drop` already carry the right payload regardless.
    is_valid_target: bool,
    /// Published whenever the pointer is over this zone during a drag, hit or not: sets this
    /// zone as the hover target if valid, or explicitly clears it otherwise — so moving onto an
    /// invalid row or a blank one still drops any stale highlight an earlier valid row left.
    on_hover: Message,
    /// Published on release while hovered here during a drag: `NavDropped` for a valid target,
    /// `NavDragCancelled` for an invalid one — the caller already decided which.
    on_drop: Message,
    /// The root wrapper alone also claims a release that lands nowhere valid at all: outside
    /// every row and outside its own bounds too, the drag simply has no target.
    on_cancel: Option<Message>,
    /// The root wrapper alone also clears the hover highlight when the pointer leaves the whole
    /// nav area without releasing — nothing else is left to notice that.
    on_leave: Option<Message>,
    /// Whether the drag-copy modifier is currently held, for the `Copy`/`Grab` cursor.
    copy_held: bool,
}

/// Where this zone's own press stands, and whether some row's drag is already running — shared
/// by every zone so the gesture's state doesn't scatter across loose arguments.
pub(crate) struct NavPressState {
    /// Where this row's own press began; always `None` for the root wrapper, which is a drop
    /// target but never a drag source.
    pub(crate) origin: Option<Point>,
    pub(crate) dragging: bool,
    /// Whether the drag-copy modifier is currently held, for the `Copy`/`Grab` cursor.
    pub(crate) copy_held: bool,
}

/// What this zone resolves to as a drop target: whether it is a legal one at all (a file row, or
/// a folder or root failing `domain::create::is_valid_drop_target`, never is), the message that
/// sets or clears it as the current hover target, and the message a release should publish —
/// already `NavDropped` for a valid target or `NavDragCancelled` otherwise, the caller having
/// decided which.
pub(crate) struct NavDropOutcome<Message> {
    pub(crate) valid: bool,
    pub(crate) on_hover: Message,
    pub(crate) on_drop: Message,
}

impl<'a, Message: Clone + 'a> NavDragZone<'a, Message> {
    /// A draggable nav row: `content` is the row exactly as built today (button, context menu,
    /// selection highlight and all) — this only adds the gesture around it.
    pub(crate) fn row(
        content: impl Into<Element<'a, Message>>,
        press: NavPressState,
        on_press_start: impl Fn(Point) -> Message + 'a,
        on_drag_start: Message,
        on_press_end: Message,
        outcome: NavDropOutcome<Message>,
    ) -> Self {
        Self {
            content: content.into(),
            ghost: iced::widget::Space::new().into(),
            on_press_start: Some(Box::new(on_press_start)),
            press_origin: press.origin,
            on_drag_start: Some(on_drag_start),
            on_press_end: Some(on_press_end),
            dragging: press.dragging,
            is_valid_target: outcome.valid,
            on_hover: outcome.on_hover,
            on_drop: outcome.on_drop,
            on_cancel: None,
            on_leave: None,
            copy_held: press.copy_held,
        }
    }

    /// The list's root/blank-area background: usually a valid target (the workspace root), and
    /// the only zone that answers a release landing nowhere else, or the pointer leaving the nav
    /// entirely without releasing. `outcome.valid` is false on the rare occasion the root itself
    /// is not a legal destination (the dragged item already sits at the workspace's top level).
    pub(crate) fn root(
        content: impl Into<Element<'a, Message>>,
        press: NavPressState,
        outcome: NavDropOutcome<Message>,
        on_cancel: Message,
        on_leave: Message,
        ghost: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            content: content.into(),
            ghost: ghost.into(),
            on_press_start: None,
            press_origin: None,
            on_drag_start: None,
            on_press_end: None,
            dragging: press.dragging,
            is_valid_target: outcome.valid,
            on_hover: outcome.on_hover,
            on_drop: outcome.on_drop,
            on_cancel: Some(on_cancel),
            on_leave: Some(on_leave),
            copy_held: press.copy_held,
        }
    }
}

impl<Message: Clone> Widget<Message, iced::Theme, iced::Renderer> for NavDragZone<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.ghost)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.content.as_widget(), self.ghost.as_widget()]);
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let bounds = layout.bounds();
        match event {
            // Read regardless of whether the row underneath (button, or its own inner
            // mouse_area) already captured this same press for its click behavior — a plain
            // click still fires exactly as it does today; this only starts watching for a drag.
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if !self.dragging
                    && let Some(on_press_start) = &self.on_press_start
                    && let Some(point) = cursor.position_over(bounds)
                {
                    shell.publish(on_press_start(point));
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                // Tracked regardless of `self.dragging` so the ghost's position is already
                // live the instant a drag starts, not stale from before it (STORY-075). Only
                // the root wrapper (`on_cancel.is_some()`) ever builds a ghost overlay from it.
                if self.on_cancel.is_some() {
                    tree.state.downcast_mut::<State>().cursor_position = cursor.position();
                }
                if !self.dragging {
                    if let Some(origin) = self.press_origin
                        && let Some(on_drag_start) = &self.on_drag_start
                        && let Some(point) = cursor.position()
                        && point.distance(origin) > DRAG_THRESHOLD
                    {
                        shell.publish(on_drag_start.clone());
                    }
                } else if !shell.is_event_captured() {
                    if cursor.position_over(bounds).is_some() {
                        shell.publish(self.on_hover.clone());
                        shell.capture_event();
                    } else if let Some(on_leave) = &self.on_leave {
                        shell.publish(on_leave.clone());
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if self.dragging {
                    if !shell.is_event_captured() {
                        if cursor.position_over(bounds).is_some() {
                            shell.publish(self.on_drop.clone());
                            shell.capture_event();
                        } else if let Some(on_cancel) = &self.on_cancel {
                            shell.publish(on_cancel.clone());
                        }
                    }
                } else if self.press_origin.is_some()
                    && let Some(on_press_end) = &self.on_press_end
                {
                    shell.publish(on_press_end.clone());
                }
            }
            _ => {}
        }
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.dragging && self.is_valid_target && cursor.is_over(layout.bounds()) {
            return if self.copy_held {
                mouse::Interaction::Copy
            } else {
                mouse::Interaction::Grab
            };
        }
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        // `cursor.position_over(bounds)` elsewhere in this widget compares directly against
        // `layout.bounds()` with no translation applied, so the cursor position already
        // tracked above is in that same untranslated local frame; overlays render in a flat
        // layer outside it, so `translation` converts into that frame, the same way the
        // `Tooltip` widget's own `FollowCursor` overlay does (`iced_widget-0.14.2/src/tooltip.rs`).
        let cursor_position = tree.state.downcast_ref::<State>().cursor_position;
        let (content_tree, ghost_tree) = tree.children.split_at_mut(1);
        let content_overlay = self.content.as_widget_mut().overlay(
            &mut content_tree[0],
            layout,
            renderer,
            viewport,
            translation,
        );
        let ghost_overlay = (self.on_cancel.is_some() && self.dragging)
            .then_some(cursor_position)
            .flatten()
            .map(|position| {
                overlay::Element::new(Box::new(DragGhost {
                    position: position + translation,
                    ghost: &mut self.ghost,
                    tree: &mut ghost_tree[0],
                }))
            });
        if content_overlay.is_some() || ghost_overlay.is_some() {
            Some(
                overlay::Group::with_children(
                    content_overlay.into_iter().chain(ghost_overlay).collect(),
                )
                .overlay(),
            )
        } else {
            None
        }
    }
}

impl<'a, Message: Clone + 'a> From<NavDragZone<'a, Message>> for Element<'a, Message> {
    fn from(zone: NavDragZone<'a, Message>) -> Self {
        Element::new(zone)
    }
}

/// Floats [`NavDragZone::ghost`] beside the cursor while a drag is underway (STORY-075), the
/// root wrapper's own small preview, positioned like the `Tooltip` widget's `FollowCursor`
/// variant does, offset by [`GHOST_OFFSET`] so it doesn't sit under the pointer tip.
struct DragGhost<'a, 'b, Message> {
    position: Point,
    ghost: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
}

impl<Message> overlay::Overlay<Message, iced::Theme, iced::Renderer>
    for DragGhost<'_, '_, Message>
{
    fn layout(&mut self, renderer: &iced::Renderer, _bounds: Size) -> layout::Node {
        let node = self.ghost.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, Size::INFINITE),
        );
        node.translate(Vector::new(
            self.position.x + GHOST_OFFSET.x,
            self.position.y + GHOST_OFFSET.y,
        ))
    }
    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        self.ghost.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            mouse::Cursor::Unavailable,
            &Rectangle::with_size(Size::INFINITE),
        );
    }
}
