// SPDX-License-Identifier: GPL-3.0-or-later
//! A native-feeling macOS look — a unified toolbar, rounded sidebar cards,
//! subtle borders, and a green accent for selection and
//! primary actions — available in both a light and a dark [`Appearance`].
//! Setting `primary`/`success` to the accent green in [`palette`] is what
//! makes iced's *built-in* widget styles (`button::primary`, a focused
//! `text_input`, …) already pick up the accent for free; the style helpers
//! below only exist for the few places that need a look the built-ins
//! don't provide (panels, pills, selectable rows, icon buttons).
use crate::config::{AppearanceChoice, Config, ParsedPalette, Rgb, ThemeError};
use iced::widget::{button, container};
use iced::{Background, Border, Color};

/// Which palette is active. Detected once at launch from the
/// OS setting (see `app::detect_appearance`); the app does not currently
/// watch for the OS setting changing underneath it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceKind {
    Light,
    Dark,
    Nord,
    Solarized,
}

#[derive(Clone, Copy, Debug)]
pub struct Appearance {
    pub kind: AppearanceKind,
    pub colors: Colors,
}

impl Appearance {
    pub const LIGHT: Self = Self {
        kind: AppearanceKind::Light,
        colors: LIGHT,
    };
    pub const DARK: Self = Self {
        kind: AppearanceKind::Dark,
        colors: DARK,
    };
    pub const NORD: Self = Self {
        kind: AppearanceKind::Nord,
        colors: NORD,
    };
    pub const SOLARIZED: Self = Self {
        kind: AppearanceKind::Solarized,
        colors: SOLARIZED,
    };

    /// Resolves the configured appearance, applying user palette overrides.
    /// Every palette is validated, even those not currently visible.
    pub fn from_config(config: &Config, system: AppearanceKind) -> Result<Self, ThemeError> {
        let kind = match config.theme.appearance {
            AppearanceChoice::System => system,
            AppearanceChoice::Light => AppearanceKind::Light,
            AppearanceChoice::Dark => AppearanceKind::Dark,
            AppearanceChoice::Nord => AppearanceKind::Nord,
            AppearanceChoice::Solarized => AppearanceKind::Solarized,
        };
        let parsed = config.theme.parse()?;
        let (mut active, overrides) = match kind {
            AppearanceKind::Light => (Self::LIGHT, parsed.light),
            AppearanceKind::Dark => (Self::DARK, parsed.dark),
            AppearanceKind::Nord => (Self::NORD, parsed.nord),
            AppearanceKind::Solarized => (Self::SOLARIZED, parsed.solarized),
        };
        active.colors.apply(&overrides);
        Ok(active)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub background: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    /// Text color used *on top of* an accent-colored fill. The accent
    /// green sits at ~0.65 relative luminance in both palettes, so a dark
    /// foreground reads far better there than white in either mode.
    pub on_accent: Color,
    pub danger: Color,
    pub warning: Color,
    pub resize: Color,
    pub file_icon: Color,
    pub folder_icon: Color,
    pub utility_icon: Color,
}

impl Colors {
    fn apply(&mut self, overrides: &ParsedPalette) {
        macro_rules! apply {
            ($($name:ident),+ $(,)?) => {
                $(if let Some(Rgb(r, g, b)) = overrides.$name {
                    self.$name = Color::from_rgb8(r, g, b);
                })+
            };
        }
        apply!(
            background,
            surface,
            surface_alt,
            border,
            text,
            text_muted,
            accent,
            on_accent,
            danger,
            warning,
            resize,
            file_icon,
            folder_icon,
            utility_icon
        );
    }
}

const DARK: Colors = Colors {
    background: Color::from_rgb(0.110, 0.110, 0.122),
    surface: Color::from_rgb(0.145, 0.145, 0.157),
    surface_alt: Color::from_rgb(0.176, 0.176, 0.188),
    border: Color::from_rgb(0.231, 0.231, 0.247),
    text: Color::from_rgb(0.902, 0.902, 0.910),
    text_muted: Color::from_rgb(0.557, 0.557, 0.576),
    accent: Color::from_rgb(0.188, 0.820, 0.345),
    on_accent: Color::from_rgb(0.071, 0.086, 0.063),
    danger: Color::from_rgb(1.0, 0.420, 0.420),
    warning: Color::from_rgb(0.937, 0.729, 0.243),
    resize: Color::from_rgb8(255, 149, 0),
    file_icon: Color::from_rgb8(129, 184, 235),
    folder_icon: Color::from_rgb8(237, 187, 103),
    utility_icon: Color::from_rgb8(159, 196, 174),
};

const LIGHT: Colors = Colors {
    background: Color::from_rgb(0.965, 0.965, 0.973),
    surface: Color::from_rgb(1.0, 1.0, 1.0),
    surface_alt: Color::from_rgb(0.929, 0.929, 0.945),
    border: Color::from_rgb(0.859, 0.859, 0.871),
    text: Color::from_rgb(0.102, 0.102, 0.118),
    text_muted: Color::from_rgb(0.447, 0.447, 0.478),
    accent: Color::from_rgb(0.102, 0.690, 0.306),
    on_accent: Color::from_rgb(0.071, 0.086, 0.063),
    danger: Color::from_rgb(0.808, 0.169, 0.169),
    warning: Color::from_rgb(0.722, 0.514, 0.027),
    resize: Color::from_rgb8(214, 107, 0),
    file_icon: Color::from_rgb8(46, 105, 163),
    folder_icon: Color::from_rgb8(154, 105, 30),
    utility_icon: Color::from_rgb8(42, 119, 75),
};

const NORD: Colors = Colors {
    background: Color::from_rgb8(46, 52, 64),
    surface: Color::from_rgb8(59, 66, 82),
    surface_alt: Color::from_rgb8(67, 76, 94),
    border: Color::from_rgb8(76, 86, 106),
    text: Color::from_rgb8(236, 239, 244),
    text_muted: Color::from_rgb8(216, 222, 233),
    accent: Color::from_rgb8(136, 192, 208),
    on_accent: Color::from_rgb8(46, 52, 64),
    danger: Color::from_rgb8(191, 97, 106),
    warning: Color::from_rgb8(235, 203, 139),
    resize: Color::from_rgb8(208, 135, 112),
    file_icon: Color::from_rgb8(129, 161, 193),
    folder_icon: Color::from_rgb8(235, 203, 139),
    utility_icon: Color::from_rgb8(163, 190, 140),
};

const SOLARIZED: Colors = Colors {
    background: Color::from_rgb8(0, 43, 54),
    surface: Color::from_rgb8(7, 54, 66),
    surface_alt: Color::from_rgb8(12, 68, 81),
    border: Color::from_rgb8(38, 89, 99),
    text: Color::from_rgb8(238, 232, 213),
    text_muted: Color::from_rgb8(147, 161, 161),
    accent: Color::from_rgb8(42, 161, 152),
    on_accent: Color::from_rgb8(0, 43, 54),
    danger: Color::from_rgb8(220, 50, 47),
    warning: Color::from_rgb8(181, 137, 0),
    resize: Color::from_rgb8(203, 75, 22),
    file_icon: Color::from_rgb8(38, 139, 210),
    folder_icon: Color::from_rgb8(181, 137, 0),
    utility_icon: Color::from_rgb8(42, 161, 152),
};

pub const fn colors(appearance: Appearance) -> Colors {
    appearance.colors
}

pub fn palette(appearance: Appearance) -> iced::theme::Palette {
    let c = colors(appearance);
    iced::theme::Palette {
        background: c.background,
        text: c.text,
        primary: c.accent,
        success: c.accent,
        warning: c.warning,
        danger: c.danger,
    }
}

pub fn theme(appearance: Appearance) -> iced::Theme {
    let name = match appearance.kind {
        AppearanceKind::Light => "Finder Light",
        AppearanceKind::Dark => "Finder Dark",
        AppearanceKind::Nord => "Nord",
        AppearanceKind::Solarized => "Solarized Dark",
    };
    iced::Theme::custom(name.to_string(), palette(appearance))
}

/// The primary sidebar's recessed "well": same color as the window
/// background, filling the margin around the (rounded) sidebar panel so
/// it reads as set into a cavity rather than flush against the edge. Also
/// doubles as the drag handle's resting fill, so the handle disappears
/// into the well until hovered (the cursor icon carries the affordance).
pub fn sidebar_well(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.background)),
        ..container::Style::default()
    }
}

/// A rounded sidebar card inside a [`sidebar_well`], shared by the file
/// list, outline, and document details.
pub fn sidebar_card(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

/// The highlight painted behind a drag-selected run of rendered text, as a
/// translucent accent so the text's own color still reads on top of it —
/// the same idea as the active find match, at lower opacity so it doesn't
/// compete with it when both land on the same text.
pub fn selection_background(appearance: Appearance) -> Color {
    Color {
        a: 0.35,
        ..colors(appearance).accent
    }
}

/// A translucent orange cue fades while a gutter handle is hovered or dragged.
/// Peak alpha of the resize cue: present enough to find, quiet enough not to compete with content.
const RESIZE_CUE_ALPHA: f32 = 0.3;

pub fn resize_color(appearance: Appearance, opacity: f32) -> Color {
    let color = colors(appearance).resize;
    Color {
        a: RESIZE_CUE_ALPHA * opacity,
        ..color
    }
}

pub fn resize_handle(appearance: Appearance, opacity: f32) -> container::Style {
    container::Style {
        background: (opacity > 0.0).then(|| Background::Color(resize_color(appearance, opacity))),
        ..container::Style::default()
    }
}

/// A quiet footer surface, between the window background and the card surface.
pub fn footer_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(Color {
            r: c.background.r * 0.7 + c.surface.r * 0.3,
            g: c.background.g * 0.7 + c.surface.g * 0.3,
            b: c.background.b * 0.7 + c.surface.b * 0.3,
            a: 1.0,
        })),
        ..container::Style::default()
    }
}

pub fn footer_divider(appearance: Appearance) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color {
            a: 0.55,
            ..colors(appearance).border
        })),
        ..container::Style::default()
    }
}

/// The top toolbar, divided from the content below it.
pub fn toolbar_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

/// The compact Files strip under the toolbar: a recessed fill with no border
/// of its own, since a divider is drawn beneath it.
pub fn mini_nav_panel(appearance: Appearance) -> container::Style {
    container::Style {
        background: Some(Background::Color(colors(appearance).surface_alt)),
        ..container::Style::default()
    }
}

pub fn dialog_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

/// Compact in-window menu titles, separate from the width of their popups.
#[cfg(not(target_os = "macos"))]
pub fn menu_bar_button(
    appearance: Appearance,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| button::Style {
        background: matches!(status, button::Status::Hovered | button::Status::Pressed)
            .then_some(Background::Color(c.surface_alt))
            .or_else(|| active.then_some(Background::Color(c.surface_alt))),
        text_color: c.text,
        border: Border {
            radius: 5.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Small floating label shown when hovering a toolbar control.
pub fn tooltip_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        text_color: Some(c.text),
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.22,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..container::Style::default()
    }
}

pub fn menu_popup(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.22,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    }
}

pub fn menu_item(appearance: Appearance) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let highlighted = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: highlighted.then_some(Background::Color(c.surface_alt)),
            text_color: c.text,
            border: Border {
                radius: 5.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// A translucent, rounded banner for the error message.
pub fn error_banner(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        text_color: Some(c.danger),
        background: Some(Background::Color(Color {
            a: 0.12,
            ..c.danger
        })),
        border: Border {
            color: c.danger,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

/// A fully-rounded "pill" wrapper for the search box — the `text_input`
/// inside is styled transparent (via [`search_pill_input`]) so this
/// container's background/border reads as a single pill shape.
pub fn search_pill(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..container::Style::default()
    }
}

/// The `text_input` nested inside [`search_pill`] — no background/border
/// of its own, since the wrapping container already draws the pill.
pub fn search_pill_input(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, iced::widget::text_input::Status) -> iced::widget::text_input::Style {
    let c = colors(appearance);
    move |_theme, _status| iced::widget::text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: c.text_muted,
        placeholder: c.text_muted,
        value: c.text,
        selection: c.accent,
    }
}

/// A selectable row in a flat list (file list, outline). Selected rows get
/// a solid accent-green pill; everything else is transparent with a faint
/// hover highlight.
pub fn sidebar_row(
    appearance: Appearance,
    selected: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        // Pressed keeps a fill so the highlight never drops out between hover and selection.
        let background = if selected {
            c.accent
        } else if matches!(status, button::Status::Pressed) {
            c.border
        } else if matches!(status, button::Status::Hovered) {
            c.surface_alt
        } else {
            Color::TRANSPARENT
        };

        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected { c.on_accent } else { c.text },
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// A borderless, square icon button for the toolbar (sidebar toggle,
/// inspector toggle, share). Picks up a faint fill on hover/press so it
/// reads as interactive without looking like a bordered form control.
pub fn icon_button(
    appearance: Appearance,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = if active {
            Some(Background::Color(Color {
                a: 0.16,
                ..c.accent
            }))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(c.surface_alt)),
                button::Status::Pressed => Some(Background::Color(c.border)),
                _ => None,
            }
        };

        button::Style {
            background,
            text_color: if active { c.accent } else { c.text },
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

pub fn pick_list(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, iced::widget::pick_list::Status) -> iced::widget::pick_list::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let border_color = match status {
            iced::widget::pick_list::Status::Hovered
            | iced::widget::pick_list::Status::Opened { .. } => c.accent,
            _ => c.border,
        };
        iced::widget::pick_list::Style {
            text_color: c.text,
            placeholder_color: c.text_muted,
            handle_color: c.text_muted,
            background: Background::Color(c.surface),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 7.0.into(),
            },
        }
    }
}

pub fn menu(appearance: Appearance) -> iced::overlay::menu::Style {
    let c = colors(appearance);
    iced::overlay::menu::Style {
        background: Background::Color(c.surface),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        text_color: c.text,
        selected_text_color: c.on_accent,
        selected_background: Background::Color(c.accent),
        shadow: iced::Shadow {
            color: Color {
                a: 0.22,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 16.0,
        },
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;

    fn load(raw: &str) -> Config {
        toml::from_str(raw).unwrap()
    }

    #[test]
    fn partial_palette_overrides_active_color_only() {
        let config = load("[theme]\nappearance = 'light'\n[theme.light]\nfile_icon = '#123456'\n");
        let active = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
        assert_eq!(active.kind, AppearanceKind::Light);
        assert_eq!(active.colors.file_icon, Color::from_rgb8(0x12, 0x34, 0x56));
        assert_eq!(active.colors.background, LIGHT.background);
    }

    #[test]
    fn nord_and_solarized_choices_load_their_palettes_and_overrides() {
        let config = load("[theme]\nappearance = 'nord'\n[theme.nord]\naccent = '#123456'\n");
        let nord = Appearance::from_config(&config, AppearanceKind::Light).unwrap();
        assert_eq!(nord.kind, AppearanceKind::Nord);
        assert_eq!(nord.colors.accent, Color::from_rgb8(0x12, 0x34, 0x56));

        let config = load("[theme]\nappearance = 'solarized'\n");
        let solarized = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
        assert_eq!(solarized.kind, AppearanceKind::Solarized);
        assert_eq!(solarized.colors.background, SOLARIZED.background);
    }

    #[test]
    fn invalid_inactive_palette_is_reported() {
        let config = load("[theme]\nappearance = 'light'\n[theme.dark]\naccent = 'red'\n");
        assert!(
            Appearance::from_config(&config, AppearanceKind::Light)
                .unwrap_err()
                .to_string()
                .contains("theme.dark.accent")
        );
    }
}
