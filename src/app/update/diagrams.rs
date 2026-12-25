// SPDX-License-Identifier: GPL-3.0-or-later
//! Rendering and rasterizing the open document's `mermaid` fences off the UI thread
//! (STORY-056), following the same plan/load/finish flow `app::update::images` uses for images.

use crate::app::{Message, Mode, State};
use crate::domain::diagrams;
use crate::domain::images::Decoded;
use crate::domain::raster;
use crate::ui::diagrams::PendingRender;
use crate::ui::fonts;
use iced::Task;
use iced::widget::image;

impl State {
    /// Resolves the open document's `mermaid` fences and starts rendering the ones not already
    /// current for the active theme and scale. Called whenever a document is opened or
    /// reloaded, and whenever the theme, zoom, or (once the app tracks it) display scale
    /// changes.
    ///
    /// Scale is `self.zoom` alone for now: this app has no display-scale (`HiDPI`) awareness yet,
    /// so there is nothing further to multiply by. `ui::diagrams::DiagramStore::plan` already
    /// takes a single `scale: f32`, so wiring in a real display scale later is a one-line change
    /// here, not a `DiagramStore` redesign.
    pub(crate) fn load_diagrams(&mut self) -> Task<Message> {
        let Mode::Folder {
            selected: Some(doc),
            ..
        } = &self.mode
        else {
            self.diagrams.clear();
            return Task::none();
        };
        let sources = diagrams::mermaid_sources(&doc.items);
        let palette = crate::ui::diagrams::palette(self.appearance);
        let scale = self.zoom;
        let pending = self.diagrams.plan(sources, &palette, scale);
        Task::batch(pending.into_iter().map(render_one))
    }

    pub(crate) fn update_diagrams(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::DiagramRendered(source, palette, scale, result) => {
                self.diagrams.finish(&source, &palette, scale, result);
                // The fence's rendered element just swapped (source lines <-> diagram image, or
                // one bitmap for another at a different scale): the minimap's measured block
                // positions below it are now stale until this runs.
                self.measure_preview_soon()
            }
            Message::ToggleDiagramSource(source) => {
                if !self.diagrams_shown_as_source.remove(&source) {
                    self.diagrams_shown_as_source.insert(source);
                }
                // Toggling source <-> diagram changes this fence's height too.
                self.measure_preview_soon()
            }
            Message::CopyDiagramSource(source) => iced::clipboard::write(source),
            _ => unreachable!("diagram messages are routed by State::update"),
        }
    }
}

fn render_one(pending: PendingRender) -> Task<Message> {
    let PendingRender {
        source,
        palette,
        scale,
    } = pending;
    Task::perform(
        {
            let source = source.clone();
            let palette = palette.clone();
            async move {
                tokio::task::spawn_blocking(move || {
                    diagrams::render(&source, &palette)
                        .map_err(|error| error.to_string())
                        .and_then(|svg| {
                            raster::rasterize(&svg, scale, &fonts::DIAGRAM_FONTS)
                                .map_err(|error| error.to_string())
                        })
                        .map(decoded_to_handle)
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            }
        },
        move |result| {
            Message::DiagramRendered(source.clone(), Box::new(palette.clone()), scale, result)
        },
    )
}

/// `domain::raster::rasterize` only ever returns `Decoded::Raster` (it rasterizes an SVG to a
/// bitmap; it has no path that produces `Decoded::Svg`) — this just extracts the bitmap into the
/// `image::Handle` iced needs to draw it.
fn decoded_to_handle(decoded: Decoded) -> image::Handle {
    match decoded {
        Decoded::Raster {
            width,
            height,
            rgba,
        } => image::Handle::from_rgba(width, height, rgba),
        Decoded::Svg(_) => unreachable!("domain::raster::rasterize never returns Decoded::Svg"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mode;
    use crate::domain::document::Document;

    const FENCE: &str = "flowchart LR\nA --> B\n";

    /// A `State` with one open document, in its own scratch folder (dropped, folder and all,
    /// when the returned guard goes out of scope).
    fn state_with_document(markdown: &str) -> (State, crate::testutil::ScratchDir) {
        let root = crate::testutil::scratch_dir("diagrams-state");
        let path = root.join("doc.md");
        std::fs::write(&path, markdown).unwrap();
        let doc = Document::open(path.clone()).unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: root.path().to_path_buf(),
            files: vec![path],
            query: String::new(),
            selected: Some(doc),
        };
        (state, root)
    }

    fn fenced_document() -> (State, crate::testutil::ScratchDir) {
        state_with_document(&format!("```mermaid\n{FENCE}```"))
    }

    #[test]
    fn opening_a_document_with_a_fence_plans_a_render() {
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Loading)
        ));
    }

    #[test]
    fn a_document_with_no_fence_plans_nothing() {
        let (mut state, _root) = state_with_document("plain text, no diagram here");
        let _ = state.load_diagrams();
        assert!(state.diagrams.is_empty());
    }

    #[test]
    fn a_finished_render_makes_the_diagram_ready() {
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        let palette = crate::ui::diagrams::palette(state.appearance);
        let scale = state.zoom;
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(palette),
            scale,
            Ok(image::Handle::from_rgba(1, 1, vec![0; 4])),
        ));
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Ready(_))
        ));
    }

    #[test]
    fn a_finished_render_asks_the_minimap_to_remeasure() {
        // STORY-056.07: a fence's rendered height changes (source lines -> diagram image), so
        // the minimap's measured block positions below it would go stale without this.
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        let before = state.minimap.measure_generation;
        let palette = crate::ui::diagrams::palette(state.appearance);
        let scale = state.zoom;
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(palette),
            scale,
            Ok(image::Handle::from_rgba(1, 1, vec![0; 4])),
        ));
        assert_ne!(before, state.minimap.measure_generation);
    }

    #[test]
    fn toggling_diagram_source_also_asks_the_minimap_to_remeasure() {
        let (mut state, _root) = fenced_document();
        let before = state.minimap.measure_generation;
        let _ = state.update_diagrams(Message::ToggleDiagramSource(FENCE.to_string()));
        assert_ne!(before, state.minimap.measure_generation);
    }

    #[test]
    fn an_unchanged_source_does_not_replan() {
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        let palette = crate::ui::diagrams::palette(state.appearance);
        let scale = state.zoom;
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(palette),
            scale,
            Ok(image::Handle::from_rgba(1, 1, vec![0; 4])),
        ));
        // Reloading the same, unchanged document must not drop the diagram back to Loading.
        let _ = state.load_diagrams();
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Ready(_))
        ));
    }

    #[test]
    fn a_zoom_change_plans_again_but_keeps_the_old_bitmap_until_the_new_one_is_ready() {
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        let palette = crate::ui::diagrams::palette(state.appearance);
        let scale = state.zoom;
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(palette),
            scale,
            Ok(image::Handle::from_rgba(1, 1, vec![0; 4])),
        ));
        state.zoom_in();
        let _ = state.load_diagrams();
        // Still showing the ready bitmap from before the zoom, not a blank Loading state.
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Ready(_))
        ));
    }

    #[test]
    fn a_theme_change_plans_again_and_a_stale_result_is_dropped() {
        let (mut state, _root) = fenced_document();
        let _ = state.load_diagrams();
        let dark_palette = crate::ui::diagrams::palette(state.appearance);
        let scale = state.zoom;
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(dark_palette.clone()),
            scale,
            Ok(image::Handle::from_rgba(1, 1, vec![0; 4])),
        ));
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Ready(_))
        ));

        state.appearance = crate::ui::theme::Appearance::LIGHT;
        let _ = state.load_diagrams();

        // A result that still carries the old (dark) palette is stale: it must not clobber the
        // bitmap the preview is still showing.
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(dark_palette),
            scale,
            Err("stale result".to_string()),
        ));
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Ready(_))
        ));

        // The result for the current (light) palette does land.
        let light_palette = crate::ui::diagrams::palette(crate::ui::theme::Appearance::LIGHT);
        let _ = state.update_diagrams(Message::DiagramRendered(
            FENCE.to_string(),
            Box::new(light_palette),
            scale,
            Err("real failure".to_string()),
        ));
        assert!(matches!(
            state.diagrams.slot(FENCE),
            Some(crate::ui::diagrams::Slot::Failed(reason)) if reason == "real failure"
        ));
    }

    #[test]
    fn toggling_diagram_source_flips_membership_each_time() {
        let (mut state, _root) = fenced_document();
        assert!(!state.diagrams_shown_as_source.contains(FENCE));

        let _ = state.update_diagrams(Message::ToggleDiagramSource(FENCE.to_string()));
        assert!(state.diagrams_shown_as_source.contains(FENCE));

        let _ = state.update_diagrams(Message::ToggleDiagramSource(FENCE.to_string()));
        assert!(!state.diagrams_shown_as_source.contains(FENCE));
    }
}
