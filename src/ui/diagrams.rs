// SPDX-License-Identifier: GPL-3.0-or-later
//! Deriving a diagram's colors from the active appearance, and (once wired in by
//! STORY-056.05) the load state of every `mermaid` fence in the open document.

use crate::domain::diagrams::DiagramPalette;
use crate::ui::theme::{self, Appearance};
use iced::Color;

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
}
