// SPDX-License-Identifier: GPL-3.0-or-later
//! A scrollable operation that finds the offset of a heading or find match.

/// Id of the scrollable that holds the rendered document.
pub const DOC_SCROLL: &str = "document-scroll";

pub struct LocateHeading {
    target: iced::advanced::widget::Id,
    content_y: Option<f32>,
    position: Option<f32>,
}

impl LocateHeading {
    pub fn new(index: usize) -> Self {
        Self::for_id(format!("document-heading-{index}"))
    }

    pub fn for_id(id: String) -> Self {
        Self {
            target: id.into(),
            content_y: None,
            position: None,
        }
    }
}

impl iced::advanced::widget::Operation<Option<f32>> for LocateHeading {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<Option<f32>>),
    ) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::advanced::widget::Id>,
        _bounds: iced::Rectangle,
        content_bounds: iced::Rectangle,
        _translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::advanced::widget::Id::new(DOC_SCROLL)) {
            self.content_y = Some(content_bounds.y);
        }
    }

    fn container(&mut self, id: Option<&iced::advanced::widget::Id>, bounds: iced::Rectangle) {
        if id == Some(&self.target) {
            self.position = self.content_y.map(|origin| bounds.y - origin);
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<Option<f32>> {
        iced::advanced::widget::operation::Outcome::Some(self.position)
    }
}

/// Reads the preview's current vertical scroll offset.
pub struct ReadScroll {
    offset: Option<f32>,
}

impl ReadScroll {
    pub fn new() -> Self {
        Self { offset: None }
    }
}

impl iced::advanced::widget::Operation<Option<f32>> for ReadScroll {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<Option<f32>>),
    ) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::advanced::widget::Id>,
        _bounds: iced::Rectangle,
        _content_bounds: iced::Rectangle,
        translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::advanced::widget::Id::new(DOC_SCROLL)) {
            self.offset = Some(translation.y);
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<Option<f32>> {
        iced::advanced::widget::operation::Outcome::Some(self.offset)
    }
}
