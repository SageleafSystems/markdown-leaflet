// SPDX-License-Identifier: GPL-3.0-or-later
//! Deriving a diagram's colors from the active appearance, and tracking the load state of every
//! `mermaid` fence in the open document (`DiagramStore`, mirroring `ui::images::ImageStore`).
//! The preview reads it with [`DiagramStore::slot`]; `app::update::diagrams` fills it.

use crate::domain::diagrams::DiagramPalette;
use crate::ui::theme::{self, Appearance};
use iced::Color;
use iced::widget::image;
use std::collections::HashMap;

/// `appearance`'s colors (already carrying any user overrides from the config file — see
/// `Appearance::from_config`), mapped onto Mermaid's `themeVariables` under the `base` theme,
/// which is Mermaid's own documented mechanism for a minimal custom palette: these few colors are
/// enough for `base` to derive every other variable a diagram type needs. A theme block written
/// inside a diagram's own source still wins over this default, per Mermaid's own precedence
/// (confirmed in `domain::diagrams`'s tests) — this function only ever supplies what a diagram
/// doesn't set for itself.
pub fn palette(appearance: Appearance) -> DiagramPalette {
    let c = theme::colors(appearance);
    DiagramPalette {
        background: hex(c.background),
        primary_color: hex(c.surface_alt),
        primary_text_color: hex(c.text),
        primary_border_color: hex(c.border),
        line_color: hex(c.text_muted),
        text_color: hex(c.text),
        secondary_color: hex(c.surface),
        tertiary_color: hex(c.border),
    }
}

/// `color` as a 6-digit CSS hex string (`#rrggbb`), the format Mermaid's `themeVariables` expect.
/// Alpha is dropped: every `ui::theme::Colors` field this module reads from is opaque.
fn hex(color: Color) -> String {
    let [r, g, b, _] = color.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// What a diagram was last rendered for (or is now rendering for): the inputs that change its
/// pixels. Compared by value, the same role `ui::images::Entry::mtime` plays for files — an
/// entry whose `RenderKey` already matches the desired one needs no new render.
#[derive(Debug, Clone, PartialEq)]
struct RenderKey {
    palette: DiagramPalette,
    scale: f32,
}

/// A right-click on a `mermaid` fence, drawn as a diagram or shown as source: which fence, and
/// which state it was right-clicked in, for the menu the surrounding area opens.
#[derive(Debug, Clone)]
pub struct DiagramMenu {
    pub source: String,
    pub shown_as_source: bool,
}

/// What the preview shows for one `mermaid` fence.
#[derive(Debug, Clone)]
pub enum Slot {
    Loading,
    Ready(image::Handle),
    Failed(String),
}

#[derive(Debug)]
struct Entry {
    key: RenderKey,
    slot: Slot,
}

/// A diagram whose render/rasterize must (re)start, with the palette and scale it was planned
/// under — echoed back to `DiagramStore::finish` so a result superseded by a later `plan` before
/// it completes is dropped instead of applied.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingRender {
    pub source: String,
    pub palette: DiagramPalette,
    pub scale: f32,
}

/// The `mermaid` fences of the open document, by source text: a fence's identity is what it
/// says, not where it sits, so two identical fences share one render. Unlike `ImageStore`, a key
/// change (the palette or scale `plan` is now called with) does not drop straight to `Loading` —
/// it keeps showing the last `Ready` bitmap, stale but legible, until the new render lands, so
/// zooming or switching theme never blanks a diagram that was already drawn (STORY-056's AC 14).
#[derive(Debug, Default)]
pub struct DiagramStore {
    entries: HashMap<String, Entry>,
}

impl DiagramStore {
    /// Resolves `sources` (every `mermaid` fence's source in the open document, in any order)
    /// against `palette` and `scale`, keeps the entries still referenced, and returns the
    /// renders that need to (re)start. An entry whose key already matches is left untouched —
    /// no flicker on an unrelated reload, no re-render for an unchanged source, palette and
    /// scale. Entries no longer referenced are dropped.
    pub fn plan(
        &mut self,
        sources: impl IntoIterator<Item = impl Into<String>>,
        palette: &DiagramPalette,
        scale: f32,
    ) -> Vec<PendingRender> {
        let desired = RenderKey {
            palette: palette.clone(),
            scale,
        };
        let mut kept = HashMap::new();
        let mut pending = Vec::new();
        for source in sources {
            let source = source.into();
            if kept.contains_key(&source) {
                continue;
            }
            let entry = match self.entries.remove(&source) {
                Some(entry) if entry.key == desired => entry,
                Some(mut entry) => {
                    entry.key = desired.clone();
                    pending.push(PendingRender {
                        source: source.clone(),
                        palette: palette.clone(),
                        scale,
                    });
                    entry
                }
                None => {
                    pending.push(PendingRender {
                        source: source.clone(),
                        palette: palette.clone(),
                        scale,
                    });
                    Entry {
                        key: desired.clone(),
                        slot: Slot::Loading,
                    }
                }
            };
            kept.insert(source, entry);
        }
        self.entries = kept;
        pending
    }

    /// Records a finished render, unless `source`'s entry has since been planned under a
    /// different palette or scale (a later `plan` superseded this one before it completed).
    pub fn finish(
        &mut self,
        source: &str,
        palette: &DiagramPalette,
        scale: f32,
        result: Result<image::Handle, String>,
    ) {
        if let Some(entry) = self.entries.get_mut(source)
            && entry.key
                == (RenderKey {
                    palette: palette.clone(),
                    scale,
                })
        {
            entry.slot = match result {
                Ok(handle) => Slot::Ready(handle),
                Err(reason) => Slot::Failed(reason),
            };
        }
    }

    /// The state of the `mermaid` fence whose source is `source`, or `None` if the document has
    /// no such fence (including one that was just removed by editing).
    pub fn slot(&self, source: &str) -> Option<&Slot> {
        self.entries.get(source).map(|entry| &entry.slot)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Whether the store currently tracks any `mermaid` fence at all, for a document with none.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_dark_derive_different_palettes() {
        let light = palette(Appearance::LIGHT);
        let dark = palette(Appearance::DARK);
        assert_ne!(light, dark);
    }

    #[test]
    fn every_field_is_a_well_formed_six_digit_hex_color() {
        let DiagramPalette {
            background,
            primary_color,
            primary_text_color,
            primary_border_color,
            line_color,
            text_color,
            secondary_color,
            tertiary_color,
        } = palette(Appearance::DARK);
        for value in [
            background,
            primary_color,
            primary_text_color,
            primary_border_color,
            line_color,
            text_color,
            secondary_color,
            tertiary_color,
        ] {
            assert_eq!(value.len(), 7, "{value:?} is not #rrggbb");
            assert!(value.starts_with('#'));
            assert!(value[1..].chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn a_user_config_color_override_carries_through() {
        let mut overridden = Appearance::DARK;
        overridden.colors.surface_alt = Color::from_rgb8(0x12, 0x34, 0x56);
        assert_eq!(palette(overridden).primary_color, "#123456");
    }

    fn pal(primary: &str) -> DiagramPalette {
        DiagramPalette {
            background: "#000000".to_string(),
            primary_color: primary.to_string(),
            primary_text_color: "#ffffff".to_string(),
            primary_border_color: "#ffffff".to_string(),
            line_color: "#ffffff".to_string(),
            text_color: "#ffffff".to_string(),
            secondary_color: "#ffffff".to_string(),
            tertiary_color: "#ffffff".to_string(),
        }
    }

    fn handle() -> image::Handle {
        image::Handle::from_rgba(1, 1, vec![0; 4])
    }

    #[test]
    fn plans_each_source_once_and_an_unchanged_plan_asks_for_nothing() {
        let mut store = DiagramStore::default();
        let pending = store.plan(["A --> B", "A --> B", "C --> D"], &pal("#111111"), 1.0);
        assert_eq!(pending.len(), 2);
        assert!(matches!(store.slot("A --> B"), Some(Slot::Loading)));

        store.finish("A --> B", &pal("#111111"), 1.0, Ok(handle()));
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));

        // Same sources, same palette, same scale: nothing to do, and the ready slot stays ready.
        let pending = store.plan(["A --> B", "C --> D"], &pal("#111111"), 1.0);
        assert!(pending.is_empty());
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));
    }

    #[test]
    fn a_result_for_a_key_since_superseded_is_dropped() {
        let mut store = DiagramStore::default();
        store.plan(["A --> B"], &pal("#111111"), 1.0);
        // Re-plan under a new palette before the first render finishes.
        store.plan(["A --> B"], &pal("#222222"), 1.0);
        // The stale result, still carrying the old palette, must not land.
        store.finish("A --> B", &pal("#111111"), 1.0, Ok(handle()));
        assert!(matches!(store.slot("A --> B"), Some(Slot::Loading)));
        store.finish("A --> B", &pal("#222222"), 1.0, Ok(handle()));
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));
    }

    #[test]
    fn a_palette_or_scale_change_keeps_the_old_bitmap_visible_until_the_new_one_is_ready() {
        let mut store = DiagramStore::default();
        store.plan(["A --> B"], &pal("#111111"), 1.0);
        store.finish("A --> B", &pal("#111111"), 1.0, Ok(handle()));
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));

        // Zoom changes the scale: a new render is pending, but the slot is still Ready, not
        // Loading, so the preview keeps drawing the (stale) bitmap until the new one lands.
        let pending = store.plan(["A --> B"], &pal("#111111"), 2.0);
        assert_eq!(pending.len(), 1);
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));

        store.finish("A --> B", &pal("#111111"), 2.0, Ok(handle()));
        assert!(matches!(store.slot("A --> B"), Some(Slot::Ready(_))));
    }

    #[test]
    fn dropping_a_source_from_a_later_plan_drops_its_entry() {
        let mut store = DiagramStore::default();
        store.plan(["A --> B"], &pal("#111111"), 1.0);
        store.finish("A --> B", &pal("#111111"), 1.0, Ok(handle()));
        assert!(store.slot("A --> B").is_some());

        store.plan(Vec::<String>::new(), &pal("#111111"), 1.0);
        assert!(store.slot("A --> B").is_none());
    }

    #[test]
    fn a_failed_render_is_recorded_too() {
        let mut store = DiagramStore::default();
        let pending = store.plan(["bad"], &pal("#111111"), 1.0);
        store.finish(
            &pending[0].source,
            &pending[0].palette,
            pending[0].scale,
            Err("parse error".to_string()),
        );
        assert!(matches!(store.slot("bad"), Some(Slot::Failed(reason)) if reason == "parse error"));
    }
}
