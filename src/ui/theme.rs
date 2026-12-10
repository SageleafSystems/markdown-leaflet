// SPDX-License-Identifier: GPL-3.0-or-later
//! A native-feeling macOS look — a unified toolbar, rounded sidebar cards,
//! subtle borders, and a green accent for selection and
//! primary actions — available in both a light and a dark [`Appearance`].
//! Setting `primary`/`success` to the accent green in [`palette`] is what
//! makes iced's *built-in* widget styles (`button::primary`, a focused
//! `text_input`, …) already pick up the accent for free; the style helpers
//! below only exist for the few places that need a look the built-ins
//! don't provide (panels, pills, selectable rows, icon buttons).
use crate::config::{
    AppearanceChoice, Config, GradientConfig, GradientStyle, ParsedPalette, Rgb, ThemeError,
};
use iced::gradient::Linear;
use iced::widget::{button, container, text_editor};
use iced::{Background, Border, Color, Element, Gradient, Radians};

/// Which palette is active. Detected once at launch from the
/// OS setting (see `app::detect_appearance`); the app does not currently
/// watch for the OS setting changing underneath it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceKind {
    Slate,
    Harbor,
    Nightfall,
    Linen,
    Paper,
}

#[derive(Clone, Copy, Debug)]
pub struct Appearance {
    pub kind: AppearanceKind,
    pub colors: Colors,
    pub gradient: GradientConfig,
}

impl Appearance {
    pub const SLATE: Self = Self {
        kind: AppearanceKind::Slate,
        colors: SLATE,
        gradient: GradientConfig::DEFAULT,
    };
    pub const HARBOR: Self = Self {
        kind: AppearanceKind::Harbor,
        colors: HARBOR,
        gradient: GradientConfig::DEFAULT,
    };
    pub const NIGHTFALL: Self = Self {
        kind: AppearanceKind::Nightfall,
        colors: NIGHTFALL,
        gradient: GradientConfig::DEFAULT,
    };
    pub const LINEN: Self = Self {
        kind: AppearanceKind::Linen,
        colors: LINEN,
        gradient: GradientConfig::DEFAULT,
    };
    pub const PAPER: Self = Self {
        kind: AppearanceKind::Paper,
        colors: PAPER,
        gradient: GradientConfig::DEFAULT,
    };

    /// Resolves the configured appearance, applying user palette overrides.
    /// Every palette is validated, even those not currently visible.
    pub fn from_config(config: &Config, system: AppearanceKind) -> Result<Self, ThemeError> {
        let kind = match config.theme.appearance {
            AppearanceChoice::System => system,
            AppearanceChoice::Slate => AppearanceKind::Slate,
            AppearanceChoice::Harbor => AppearanceKind::Harbor,
            AppearanceChoice::Nightfall => AppearanceKind::Nightfall,
            AppearanceChoice::Linen => AppearanceKind::Linen,
            AppearanceChoice::Paper => AppearanceKind::Paper,
        };
        let parsed = config.theme.parse()?;
        let (mut active, overrides) = match kind {
            AppearanceKind::Slate => (Self::SLATE, parsed.slate),
            AppearanceKind::Harbor => (Self::HARBOR, parsed.harbor),
            AppearanceKind::Nightfall => (Self::NIGHTFALL, parsed.nightfall),
            AppearanceKind::Linen => (Self::LINEN, parsed.linen),
            AppearanceKind::Paper => (Self::PAPER, parsed.paper),
        };
        active.colors.apply(&overrides);
        active.gradient = config.theme.gradient.sanitized();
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

/// Dark, charcoal-navy, with Finder green for selection — the closest of
/// the five to the app's original look (issue #78).
const SLATE: Colors = Colors {
    background: Color::from_rgb8(0x1a, 0x1b, 0x24),
    surface: Color::from_rgb8(0x1f, 0x20, 0x29),
    surface_alt: Color::from_rgb8(0x26, 0x27, 0x36),
    border: Color::from_rgb8(0x36, 0x37, 0x48),
    text: Color::from_rgb8(0xe9, 0xe9, 0xee),
    text_muted: Color::from_rgb8(0x9a, 0x9a, 0xa8),
    accent: Color::from_rgb8(0x30, 0xd1, 0x58),
    on_accent: Color::from_rgb8(0x12, 0x16, 0x10),
    danger: Color::from_rgb8(0xff, 0x6b, 0x6b),
    warning: Color::from_rgb8(0xef, 0xba, 0x55),
    resize: Color::from_rgb8(0xff, 0x9f, 0x43),
    file_icon: Color::from_rgb8(0x81, 0xb8, 0xeb),
    folder_icon: Color::from_rgb8(0xed, 0xbb, 0x67),
    utility_icon: Color::from_rgb8(0x9f, 0xc4, 0xae),
};

/// Dark teal with a cyan accent and warm amber folder/git icons (issue #78).
const HARBOR: Colors = Colors {
    background: Color::from_rgb8(0x01, 0x29, 0x34),
    surface: Color::from_rgb8(0x0c, 0x35, 0x42),
    surface_alt: Color::from_rgb8(0x12, 0x41, 0x50),
    border: Color::from_rgb8(0x1f, 0x54, 0x65),
    text: Color::from_rgb8(0xf7, 0xec, 0xe0),
    text_muted: Color::from_rgb8(0xb8, 0xab, 0x95),
    accent: Color::from_rgb8(0x2d, 0xd4, 0xbf),
    on_accent: Color::from_rgb8(0x04, 0x30, 0x3a),
    danger: Color::from_rgb8(0xff, 0x6b, 0x6b),
    warning: Color::from_rgb8(0xe0, 0xa5, 0x26),
    resize: Color::from_rgb8(0xff, 0x9f, 0x43),
    file_icon: Color::from_rgb8(0x7e, 0xb6, 0xff),
    folder_icon: Color::from_rgb8(0xe3, 0xb3, 0x41),
    utility_icon: Color::from_rgb8(0x4f, 0xd1, 0xc5),
};

/// Dark slate-blue with a light cyan accent (issue #78).
const NIGHTFALL: Colors = Colors {
    background: Color::from_rgb8(0x1a, 0x1f, 0x2e),
    surface: Color::from_rgb8(0x24, 0x2a, 0x3a),
    surface_alt: Color::from_rgb8(0x2c, 0x33, 0x44),
    border: Color::from_rgb8(0x3c, 0x43, 0x57),
    text: Color::from_rgb8(0xec, 0xef, 0xf4),
    text_muted: Color::from_rgb8(0xa8, 0xb0, 0xc0),
    accent: Color::from_rgb8(0x5f, 0xb8, 0xd9),
    on_accent: Color::from_rgb8(0x1a, 0x1f, 0x2e),
    danger: Color::from_rgb8(0xbf, 0x61, 0x6a),
    warning: Color::from_rgb8(0xeb, 0xcb, 0x8b),
    resize: Color::from_rgb8(0xd0, 0x87, 0x70),
    file_icon: Color::from_rgb8(0x81, 0xa1, 0xc1),
    folder_icon: Color::from_rgb8(0xeb, 0xcb, 0x8b),
    utility_icon: Color::from_rgb8(0xa3, 0xbe, 0x8c),
};

/// Light cream/linen with a deep teal accent (issue #78).
const LINEN: Colors = Colors {
    background: Color::from_rgb8(0xfb, 0xf4, 0xe4),
    surface: Color::from_rgb8(0xf7, 0xef, 0xdd),
    surface_alt: Color::from_rgb8(0xf0, 0xe6, 0xd0),
    border: Color::from_rgb8(0xdd, 0xd0, 0xb0),
    text: Color::from_rgb8(0x33, 0x2b, 0x1e),
    text_muted: Color::from_rgb8(0x7a, 0x6f, 0x58),
    accent: Color::from_rgb8(0x0f, 0x6f, 0x66),
    on_accent: Color::from_rgb8(0xfb, 0xf4, 0xe4),
    danger: Color::from_rgb8(0xb3, 0x26, 0x1e),
    warning: Color::from_rgb8(0x8a, 0x5a, 0x00),
    resize: Color::from_rgb8(0xb5, 0x65, 0x1d),
    file_icon: Color::from_rgb8(0x2b, 0x6c, 0xb0),
    folder_icon: Color::from_rgb8(0xa6, 0x79, 0x0b),
    utility_icon: Color::from_rgb8(0x2f, 0x7a, 0x5c),
};

/// Light, near-white, with a blue accent (issue #78).
const PAPER: Colors = Colors {
    background: Color::from_rgb8(0xfd, 0xfd, 0xfe),
    surface: Color::from_rgb8(0xff, 0xff, 0xff),
    surface_alt: Color::from_rgb8(0xec, 0xef, 0xf5),
    border: Color::from_rgb8(0xd7, 0xdc, 0xe6),
    text: Color::from_rgb8(0x3a, 0x3e, 0x48),
    text_muted: Color::from_rgb8(0x6b, 0x72, 0x80),
    accent: Color::from_rgb8(0x2f, 0x6f, 0xed),
    on_accent: Color::from_rgb8(0xff, 0xff, 0xff),
    danger: Color::from_rgb8(0xd9, 0x2d, 0x20),
    warning: Color::from_rgb8(0xb5, 0x47, 0x08),
    resize: Color::from_rgb8(0xc2, 0x41, 0x0c),
    file_icon: Color::from_rgb8(0x25, 0x63, 0xeb),
    folder_icon: Color::from_rgb8(0xb4, 0x53, 0x09),
    utility_icon: Color::from_rgb8(0x0e, 0x74, 0x90),
};

pub const fn colors(appearance: Appearance) -> Colors {
    appearance.colors
}

/// Whether the theme's window background is dark, so artwork can pick its light-on-dark variant.
pub fn is_dark(appearance: Appearance) -> bool {
    let bg = colors(appearance).background;
    0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b < 0.5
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
        AppearanceKind::Slate => "Slate",
        AppearanceKind::Harbor => "Harbor",
        AppearanceKind::Nightfall => "Nightfall",
        AppearanceKind::Linen => "Linen",
        AppearanceKind::Paper => "Paper",
    };
    iced::Theme::custom(name.to_string(), palette(appearance))
}

/// The gap kept around a floating gutter card is left transparent on
/// purpose: the card now sits over the toolbar, so its margin should show
/// the toolbar's own surface and border coming through underneath — the
/// "floating on top of a continuous topbar" illusion — rather than paint
/// over them with a flat well color. Below the toolbar's height the same
/// transparency just reveals the window's background, as a recessed well
/// did before. The resize handle still disappears into this gap when idle,
/// since it only paints a color while its hover/drag opacity is above zero.
pub fn sidebar_well(_appearance: Appearance) -> container::Style {
    container::Style::default()
}

/// `c.border` softened toward `c.surface`, for a card's own inner border
/// now that the groove frame around it (see [`groove_frame`]) carries the
/// card's outer edge — the plain theme border read too strong right next
/// to that outer ring, so the two competed instead of the groove alone
/// drawing the eye (TASK-045 feedback).
fn card_inner_border(c: &Colors) -> Color {
    mix(c.border, c.surface, 0.45)
}

/// A rounded sidebar card inside a [`sidebar_well`], shared by the file
/// list, outline, and document details.
pub fn sidebar_card(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        border: Border {
            color: card_inner_border(&c),
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// Where an accent card's fill fade begins, as a fraction of its length. Above it the card is
/// the flat `surface`, so the file list's rows sit on the same fill as every other panel.
const ACCENT_FADE_START: f32 = 0.6;

/// How far the end of the `fill` style's fade leans toward the accent per unit of opacity.
/// A whole fill needs far less than a 1px ring to be noticed, and a small share keeps every
/// row's contrast unchanged. The ring itself leans by the opacity directly.
const ACCENT_FILL_MIX_PER_OPACITY: f32 = 0.2;

/// Where the ring has fully returned to flat `border` after the start, and where it begins to
/// lean toward the accent again, as fractions along the gradient line.
const ACCENT_RING_FLAT: (f32, f32) = (0.35, 0.65);

/// The card's corner radius.
pub const CARD_RADIUS: f32 = 10.0;

/// The card's border width, and so the ring's thickness.
const CARD_BORDER: f32 = 1.0;

/// Peak alpha of the accent glow at full strength, and how far it spreads in pixels.
const ACCENT_GLOW_ALPHA: f32 = 0.22;
const ACCENT_GLOW_BLUR: f32 = 5.0;

/// The gradient's angle in iced's terms, where 180° runs straight down; the tilt leans it toward
/// the bottom right.
fn gradient_angle(settings: GradientConfig) -> Radians {
    Radians(std::f32::consts::PI - settings.angle.to_radians())
}

/// An accent card's outer container. In the default [`GradientStyle::Border`] it is a ring of
/// gradient (`border`, leaning toward the accent at both ends) around the card, with a faint
/// accent glow; the card's own fill goes in [`accent_card_inner`]. In [`GradientStyle::Fill`] it is the
/// plain bordered card with a fill that fades toward the accent at one end, and the inner
/// container is transparent.
pub fn accent_card(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let settings = appearance.gradient;
    match settings.style {
        GradientStyle::Fill => {
            let tint = mix(
                c.surface,
                c.accent,
                settings.opacity * ACCENT_FILL_MIX_PER_OPACITY,
            );
            let gradient = Linear::new(gradient_angle(settings))
                .add_stop(0.0, c.surface)
                .add_stop(ACCENT_FADE_START, c.surface)
                .add_stop(1.0, tint);
            container::Style {
                background: Some(Background::Gradient(Gradient::Linear(gradient))),
                ..sidebar_card(appearance)
            }
        }
        GradientStyle::Border => {
            let flat = card_inner_border(&c);
            let tint = mix(flat, c.accent, settings.opacity);
            let gradient = Linear::new(gradient_angle(settings))
                .add_stop(0.0, tint)
                .add_stop(ACCENT_RING_FLAT.0, flat)
                .add_stop(ACCENT_RING_FLAT.1, flat)
                .add_stop(1.0, tint);
            container::Style {
                background: Some(Background::Gradient(Gradient::Linear(gradient))),
                border: Border {
                    radius: CARD_RADIUS.into(),
                    ..Border::default()
                },
                shadow: card_glow(appearance),
                ..container::Style::default()
            }
        }
    }
}

/// The padding between [`accent_card`]'s outer edge and its inner container: the ring's thickness
/// in [`GradientStyle::Border`], none in [`GradientStyle::Fill`].
pub fn accent_card_ring(appearance: Appearance) -> f32 {
    match appearance.gradient.style {
        GradientStyle::Border => CARD_BORDER,
        GradientStyle::Fill => 0.0,
    }
}

/// The inner container of an accent card: the flat `surface` fill inside the ring. Its radius
/// is the outer radius less the ring so the two curves stay concentric.
pub fn accent_card_inner(appearance: Appearance) -> container::Style {
    match appearance.gradient.style {
        GradientStyle::Border => container::Style {
            background: Some(Background::Color(colors(appearance).surface)),
            border: Border {
                radius: (CARD_RADIUS - CARD_BORDER).into(),
                ..Border::default()
            },
            ..container::Style::default()
        },
        GradientStyle::Fill => container::Style::default(),
    }
}

/// How far a status card's border and fill lean toward its tint at full `strength`, and the
/// peak alpha/spread of its glow. Kept well under `accent_card`'s own numbers: this is a state
/// signal, not decoration, and several states can be true at once in the same session, so none
/// of them should shout.
const STATUS_BORDER_MIX: f32 = 0.85;
const STATUS_FILL_MIX: f32 = 0.22;
const STATUS_GLOW_ALPHA: f32 = 0.22;
const STATUS_GLOW_BLUR: f32 = 4.0;

/// A tint and how strongly it should read, for a card whose color communicates a state rather
/// than decorating it. `strength` is 0.0–1.0; both dial together so a low-urgency state (clean,
/// synced) can still carry a whisper of its color without competing with a high-urgency one
/// (conflicted).
#[derive(Clone, Copy)]
pub struct CardTint {
    pub color: Color,
    pub strength: f32,
}

impl CardTint {
    pub fn new(color: Color, strength: f32) -> Self {
        Self { color, strength }
    }
}

/// A card that leans toward `tint.color` by `tint.strength` in its border, fill and glow — used
/// for the git status card so clean/dirty/diverged/conflicted states read as distinct at a
/// glance, and so the card has its own identity next to the plain `accent_card` used for the
/// file nav beside it (same radius and border width, so the two still read as siblings).
/// Ignores `appearance.gradient`: that setting is the user's decorative accent preference, not a
/// state signal, so it does not gate whether git state is visible.
pub fn status_card(appearance: Appearance, tint: CardTint) -> container::Style {
    let c = colors(appearance);
    let border = mix(card_inner_border(&c), tint.color, STATUS_BORDER_MIX * tint.strength);
    let fill = mix(c.surface, tint.color, STATUS_FILL_MIX * tint.strength);
    let gradient = Linear::new(gradient_angle(appearance.gradient))
        .add_stop(0.0, c.surface)
        .add_stop(ACCENT_FADE_START, c.surface)
        .add_stop(1.0, fill);
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(gradient))),
        border: Border {
            color: border,
            width: CARD_BORDER,
            radius: CARD_RADIUS.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: STATUS_GLOW_ALPHA * tint.strength,
                ..tint.color
            },
            offset: iced::Vector::ZERO,
            blur_radius: STATUS_GLOW_BLUR,
        },
        ..container::Style::default()
    }
}

/// A faint accent halo a few pixels wide around the card, scaled by the configured strength.
fn card_glow(appearance: Appearance) -> iced::Shadow {
    iced::Shadow {
        color: Color {
            a: ACCENT_GLOW_ALPHA * appearance.gradient.glow,
            ..colors(appearance).accent
        },
        offset: iced::Vector::ZERO,
        blur_radius: ACCENT_GLOW_BLUR,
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

/// A footer surface distinct from both the window background and the card
/// surface: pushed further from `background` than the old 0.7/0.3 blend
/// (TASK-045 — the footer read as the same shade as the panels above it).
pub fn footer_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let away = if is_dark(appearance) {
        lighten(c.background, 0.07)
    } else {
        darken(c.background, 0.05)
    };
    container::Style {
        background: Some(Background::Color(away)),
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

/// Blends `base` toward black by `amount` (0 = unchanged, 1 = black).
/// `base` moved `amount` (0.0–1.0) of the way toward `toward`.
fn mix(base: Color, toward: Color, amount: f32) -> Color {
    let lerp = |a: f32, b: f32| a + (b - a) * amount;
    Color::from_rgb(
        lerp(base.r, toward.r),
        lerp(base.g, toward.g),
        lerp(base.b, toward.b),
    )
}

fn darken(base: Color, amount: f32) -> Color {
    let k = 1.0 - amount;
    Color::from_rgb(base.r * k, base.g * k, base.b * k)
}

fn lighten(base: Color, amount: f32) -> Color {
    mix(base, Color::WHITE, amount)
}

/// A recessed well behind a cluster of toolbar icon buttons: darker than the surface it sits on,
/// with a thin, darker border.
pub fn icon_well(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(Color {
            a: 0.5,
            ..darken(c.surface, 0.12)
        })),
        border: Border {
            color: Color {
                a: 0.5,
                ..darken(c.surface, 0.3)
            },
            width: crate::layout::spacing::WELL_BORDER,
            radius: 999.0.into(),
        },
        ..container::Style::default()
    }
}

/// The document viewport's accent border while in Edit mode (issue #84 §7.1), its opacity driven
/// by `State::edit_border` so it fades in and out rather than snapping on. `alpha` is that
/// value, `0.0..=1.0`. A plain, animated sibling of `accent_card`, which is built for the
/// gutter cards' static gradient look rather than an animated ramp.
pub fn edit_border_style(appearance: Appearance, alpha: f32) -> container::Style {
    let c = colors(appearance);
    container::Style {
        border: Border {
            color: Color {
                a: alpha,
                ..c.accent
            },
            width: 2.0,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    }
}

/// The accent ring around the preview's Tab-focused heading or image (issue #116): a plain,
/// static sibling of `edit_border_style`'s fade — focus jumps rather than animating in, so it
/// needs no `alpha`.
pub fn focus_ring_style(appearance: Appearance) -> container::Style {
    container::Style {
        border: Border {
            color: colors(appearance).accent,
            width: 2.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

/// The accent ring around a Tab-focused link's own text span (issue #118), rather than the
/// whole block `focus_ring_style` rings a heading or image with — a link is inline inside a
/// paragraph, list item, or quote, so only its own span should ring. No fill, so the link's own
/// background (e.g. a find match) still shows through.
pub fn focus_ring_highlight(appearance: Appearance) -> iced::advanced::text::Highlight {
    iced::advanced::text::Highlight {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: colors(appearance).accent,
            width: 2.0,
            radius: 4.0.into(),
        },
    }
}

/// The source editor's look while editing (issue #84): flat `surface` fill, the ordinary
/// `border`, and text colors matching the rest of the chrome.
pub fn source_editor(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, text_editor::Status) -> text_editor::Style {
    let c = colors(appearance);
    move |_theme, _status| text_editor::Style {
        background: Background::Color(c.surface),
        border: Border::default(),
        placeholder: c.text_muted,
        value: c.text,
        selection: Color {
            a: 0.35,
            ..c.accent
        },
    }
}

/// `detail_group`'s look as a clickable button: a metric card, whose whole area copies its
/// value when pressed, with a faint hover/press fill so the press target reads as clickable.
pub fn card_button(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => lighten(c.surface_alt, 0.05),
            button::Status::Pressed => darken(c.surface_alt, 0.05),
            _ => c.surface_alt,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: c.text,
            border: Border {
                color: Color { a: 0.5, ..c.border },
                width: 1.0,
                radius: CARD_RADIUS.into(),
            },
            ..button::Style::default()
        }
    }
}

/// A rounded group of label/value rows in the inspector: a recessed fill one step off the card's
/// surface, with a faint border so it reads in both appearances.
pub fn detail_group(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// The small pill that holds a count, such as the number of headings in the outline.
pub fn count_badge(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: 999.0.into(),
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

/// A code block (or other recessed panel in rendered Markdown, such as a loading/blocked image
/// placeholder): a fill one step off the page, matched to the app's own appearance. Replaces
/// `iced`'s built-in markdown code-block style, which is always dark regardless of appearance
/// and so looked far too dark, with far too much contrast against `ui::syntax`'s light-theme
/// token colors, in a light theme (issue #138).
pub fn code_block(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        text_color: Some(c.text),
        border: Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: 4.0.into(),
        },
        ..container::Style::default()
    }
}

/// The fill, border and text color for an inline code span in rendered Markdown, matched to
/// [`code_block`] so a `` `span` `` reads as the same kind of thing as a fenced block. Replaces
/// `iced`'s built-in markdown style, which hardcodes white text on a near-black highlight
/// regardless of appearance and so was unreadable in a light theme (issue #138).
pub fn inline_code(appearance: Appearance) -> (Color, Border, Color) {
    let c = colors(appearance);
    (
        c.surface_alt,
        Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: 4.0.into(),
        },
        c.text,
    )
}

pub fn dialog_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.35,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}

/// A nested, slightly recessed panel inside a dialog for scrollable or
/// grouped content (the Shortcuts list, a file's path) — the lighter inset
/// box dialogs like it use to separate detail from the lede.
pub fn dialog_well(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    }
}

/// Overlays a 2px accent ring on `style`'s existing border when `focused`, for a dialog button
/// that Tab has moved the keyboard to (`Dialog::DiscardEditChanges`): `iced` buttons aren't
/// focusable, so this stands in for a real focus ring.
pub fn with_focus_ring(
    style: impl Fn(&iced::Theme, button::Status) -> button::Style,
    appearance: Appearance,
    focused: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let accent = colors(appearance).accent;
    move |theme, status| {
        let mut base = style(theme, status);
        if focused {
            base.border = Border {
                color: accent,
                width: 2.0,
                radius: base.border.radius,
            };
        }
        base
    }
}

/// A dialog's pill-shaped default action: solid accent fill, the same
/// treatment a native dialog gives its default button.
pub fn dialog_button_primary(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => lighten(c.accent, 0.08),
            button::Status::Pressed => darken(c.accent, 0.08),
            button::Status::Active | button::Status::Disabled => c.accent,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: c.on_accent,
            border: Border {
                radius: 999.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// A dialog's pill-shaped secondary action (Cancel, an alternate choice):
/// a neutral fill a step off the dialog's own surface.
pub fn dialog_button_secondary(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => lighten(c.surface_alt, 0.06),
            button::Status::Pressed => darken(c.surface_alt, 0.06),
            button::Status::Active | button::Status::Disabled => c.surface_alt,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: c.text,
            border: Border {
                radius: 999.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// A dialog's pill-shaped destructive action (Move to Trash): the
/// secondary fill with danger-colored text, rather than a loud red button,
/// so it still reads as a choice and not an alarm.
pub fn dialog_button_danger(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => lighten(c.surface_alt, 0.06),
            button::Status::Pressed => darken(c.surface_alt, 0.06),
            button::Status::Active | button::Status::Disabled => c.surface_alt,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: c.danger,
            border: Border {
                radius: 999.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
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

/// The menu popup's corner radius. [`MENU_GROOVE_WIDTH`] worth of radius is
/// added per nested groove ring around it, so the rings stay concentric.
pub const MENU_POPUP_RADIUS: f32 = 8.0;

/// How opaque the menu popup surface is (TASK-047 — doc-002 calls for a glass
/// panel over a real `backdrop-filter: blur()`; iced 0.14 has no backdrop-blur
/// primitive, only `Shadow::blur_radius` for drop shadows, so this alpha is the
/// achievable subset of that effect: the popup blends with whatever is drawn
/// beneath it in the same frame rather than rendering fully opaque. It stays
/// high enough that row text and icons keep full contrast against it).
const MENU_POPUP_ALPHA: f32 = 0.96;

/// A menu/popup surface distinct from the card `surface` it floats above
/// (TASK-045 — menus used `c.surface` directly, the same shade as the panels
/// behind them, so a popup didn't read as a separate floating surface). A
/// subtle straight horizontal gradient, lightest on the right edge, reads as
/// more of a distinct floating panel than a flat fill, and
/// [`MENU_POPUP_ALPHA`] gives it a glass-like translucency (TASK-047).
pub fn menu_popup(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let base = if is_dark(appearance) {
        lighten(c.surface, 0.06)
    } else {
        darken(c.surface, 0.04)
    };
    let edge = Color {
        a: MENU_POPUP_ALPHA,
        ..darken(base, 0.05)
    };
    let bright = Color {
        a: MENU_POPUP_ALPHA,
        ..lighten(base, 0.08)
    };
    // Straight horizontal (90°), lightest on the right — not tilted.
    let gradient = Linear::new(Radians(std::f32::consts::FRAC_PI_2))
        .add_stop(0.0, edge)
        .add_stop(1.0, bright);
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(gradient))),
        border: Border {
            color: mix(c.border, Color::BLACK, 0.25),
            width: 1.0,
            radius: MENU_POPUP_RADIUS.into(),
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

/// A pair of 1px edge colors for a beveled "groove"/"ridge" frame: a lighter
/// highlight and a darker shadow, blended off `base`. Prototype for
/// TASK-045 — iced's [`Border`] takes one color for all four sides, so a
/// true per-side bevel needs two nested 1px containers (one tinted with
/// `highlight`, inset by one more with `shadow`) rather than a single
/// `Border`; this just hands the caller the two colors to use for that.
/// The outer (highlight) and inner (shadow) ring colors for a groove frame.
/// The two are deliberately unbalanced: the highlight needs to read clearly
/// against the window behind it, while the inner ring sits right against
/// the panel's own border and only needs the faintest lift off it, or the
/// two rings collapse into one even darker line instead of a bevel
/// (TASK-045 feedback — the inner ring was darkened as much as the outer
/// one was lightened, so neither read as distinct from the other).
pub fn groove_colors(base: Color) -> (Color, Color) {
    (lighten(base, 0.14), darken(base, 0.12))
}

/// A plain 1px ring of `color`, rounded to `radius` so the ring's corners
/// stay concentric with the panel it frames instead of showing a square
/// behind rounded corners (TASK-045 feedback — the groove rings had no
/// radius of their own, so a flat-cornered square of color peeked out
/// around the popup's rounded corners).
pub fn groove_ring(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Wraps `content` — already drawn with a rounded corner of `inner_radius`
/// — in two concentric 1px rings: a lighter highlight just outside it, and
/// a darker shadow between the two, for the beveled "groove" look shared by
/// menu popups ([`menu_panel`](crate::app::view::menu_list::menu_panel))
/// and gutter cards (TASK-045 design polish).
pub fn groove_frame<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    base: Color,
    inner_radius: f32,
) -> container::Container<'a, Message> {
    let (highlight, shadow) = groove_colors(base);
    container(
        container(content)
            .padding(1)
            .style(move |_| groove_ring(shadow, inner_radius + 1.0)),
    )
    .padding(1)
    .style(move |_| groove_ring(highlight, inner_radius + 2.0))
}

/// The hovered/pressed menu row's own corner radius — [`MENU_POPUP_RADIUS`]
/// minus the panel's padding would collide with the panel's own rounding, so
/// this is a smaller, independent radius matching the prototype's chip shape.
const MENU_CHIP_RADIUS: f32 = 5.0;

/// A hovered or pressed menu row reads as a raised chip (doc-002), not a flat
/// tint: its own gradient fill a touch lighter than the panel, a border a
/// shade lighter than the panel's own, and a soft shadow lifting it off the
/// row list beneath — the opposite bevel direction from the recessed well
/// gutter cards use. iced has no inset shadow, so the prototype's bright
/// top-edge hairline is folded into the gradient (brightest at the top
/// stop) rather than drawn as a separate inset highlight.
fn menu_chip(appearance: Appearance) -> button::Style {
    let c = colors(appearance);
    let base = if is_dark(appearance) {
        lighten(c.surface_alt, 0.05)
    } else {
        c.surface_alt
    };
    let top = lighten(base, 0.1);
    let bottom = darken(base, 0.02);
    let gradient = Linear::new(Radians(std::f32::consts::PI))
        .add_stop(0.0, top)
        .add_stop(1.0, bottom);
    button::Style {
        background: Some(Background::Gradient(Gradient::Linear(gradient))),
        text_color: c.text,
        border: Border {
            color: lighten(base, 0.14),
            width: 1.0,
            radius: MENU_CHIP_RADIUS.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.18,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        ..button::Style::default()
    }
}

/// A hovered or pressed destructive row (e.g. Move to Trash): color only —
/// `danger` text/icon over a `danger`-tinted flat fill — never the raised
/// chip, so a destructive row stays distinguished by color alone and never
/// gains the extra border or weight a selection chip carries (doc-002, AC5).
pub fn menu_item_destructive(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let highlighted = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: highlighted.then_some(Background::Color(mix(c.surface, c.danger, 0.1))),
            text_color: c.danger,
            border: Border {
                radius: MENU_CHIP_RADIUS.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

pub fn menu_item(appearance: Appearance) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let highlighted = matches!(status, button::Status::Hovered | button::Status::Pressed);
        if highlighted {
            menu_chip(appearance)
        } else {
            button::Style {
                background: None,
                text_color: colors(appearance).text,
                border: Border {
                    radius: MENU_CHIP_RADIUS.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        }
    }
}

/// A translucent, rounded banner for the error message.
pub fn error_banner(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        text_color: Some(c.danger),
        // Opaque, not a translucent tint: the banner now floats above the document and open
        // gutter panels (issue #102), where any transparency let their content show through.
        background: Some(Background::Color(mix(c.surface, c.danger, 0.12))),
        border: Border {
            color: c.danger,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.35,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    }
}

/// The toast card's fill — shared by [`toast_fill`] and [`toast_footer`] so the footer well
/// darkens *relative to the card it sits on*, not a value baked in separately. Stepped off
/// `surface` (what the preview pane the toast floats over is actually painted with), by a fixed
/// amount big enough to read as its own card rather than blending into the pane behind it
/// (issue #126 — the toast "blends in with the background").
fn toast_background(appearance: Appearance) -> Color {
    let c = colors(appearance);
    if is_dark(appearance) {
        lighten(c.surface, 0.14)
    } else {
        darken(c.surface, 0.09)
    }
}

/// How far a toast's rounded corners curve, at its outer edge (`toast_ring`); the fill and
/// footer inside it curve at [`TOAST_RADIUS`] less [`TOAST_BORDER`], so every corner in a toast
/// stays concentric.
const TOAST_RADIUS: f32 = 12.0;

/// A toast's border thickness (issue #126) — the padding `State::notification_stack` puts
/// between [`toast_ring`] and [`toast_fill`], not a stroked `Border::width`. A stroke is drawn
/// *underneath* a container's children and would vanish anywhere an opaque child (the footer)
/// reaches the same edge, painted on top of it; a ring that's a solid background one layer further
/// out can never be painted over, because nothing in the card is allowed to reach past the
/// padding that separates them.
const TOAST_BORDER: f32 = 1.5;

/// The outer layer of a toast (issue #43): the ring-colored background behind [`toast_fill`], and
/// the card's drop shadow. See [`TOAST_BORDER`] for why this is a solid fill, not a `Border`.
pub fn toast_ring(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(mix(c.border, c.accent, 0.55))),
        border: Border {
            radius: TOAST_RADIUS.into(),
            ..Border::default()
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.45,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 5.0),
            blur_radius: 20.0,
        },
        ..container::Style::default()
    }
}

/// The padding between a toast's [`toast_ring`] and its [`toast_fill`] — the ring's thickness.
pub fn toast_ring_width() -> f32 {
    TOAST_BORDER
}

/// The toast card's flat fill inside the ring, darker than the surrounding surface and opaque
/// regardless of appearance, so it reads above whatever content it floats over rather than
/// tinting it like the error banner does. Its radius is the outer radius less the ring so the
/// two curves stay concentric.
pub fn toast_fill(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(toast_background(appearance))),
        text_color: Some(c.text),
        border: Border {
            radius: (TOAST_RADIUS - TOAST_BORDER).into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A recessed strip along a toast's bottom edge, holding its action buttons apart from the
/// title/detail text above — darker than the card, with only its bottom corners rounded, at the
/// same radius as [`toast_fill`] (not the outer ring), so it traces that curve concentrically
/// instead of a mismatched one.
pub fn toast_footer(appearance: Appearance) -> container::Style {
    container::Style {
        background: Some(Background::Color(darken(toast_background(appearance), 0.1))),
        border: Border {
            radius: iced::border::bottom(TOAST_RADIUS - TOAST_BORDER),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A toast's title or detail line (issue #126): a `text_editor` standing in for plain `text` so
/// the user can select and copy it, styled to be indistinguishable from the label it replaces —
/// no fill, no border, no editing (its `Action::Edit` cases are refused in `update_notifications`).
pub fn toast_text(
    appearance: Appearance,
    value: Color,
) -> impl Fn(&iced::Theme, text_editor::Status) -> text_editor::Style {
    let c = colors(appearance);
    move |_theme, _status| text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: value,
        value,
        selection: Color {
            a: 0.35,
            ..c.accent
        },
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

/// A toast's own action button (issue #126): bolded text in the toast's accent color, on a
/// visible "well" fill — darker than the footer it sits in even at rest, so the button reads as
/// a button without hovering, and lighter still on hover/press.
pub fn toast_action_button(
    appearance: Appearance,
    accent: Color,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let well = darken(toast_background(appearance), 0.18);
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => lighten(well, 0.08),
            button::Status::Pressed => darken(well, 0.05),
            button::Status::Active | button::Status::Disabled => well,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: accent,
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// The clear (×) button at the right end of the search pill: bare at rest, a round `border`-colored
/// fill on hover and press, since the pill itself is already `surface_alt`.
pub fn search_clear_button(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => Some(Background::Color(c.border)),
            _ => None,
        },
        text_color: c.text_muted,
        border: Border {
            radius: 999.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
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

/// Corner radius of a file-list row's highlight; the new-item field matches it.
pub const ROW_RADIUS: f32 = 6.0;

/// The nav's name field for a new or renamed item: a recessed box with a file row's corners.
pub fn name_field(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: ROW_RADIUS.into(),
        },
        ..container::Style::default()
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
                radius: ROW_RADIUS.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// A [`sidebar_row`]-style tab in a segmented control: the edge facing the capsule well is
/// rounded to `end_radius` (half the row's height makes it follow the well's own curve, so the
/// fill reads as continuous with the pill rather than a rounded rectangle dropped inside it);
/// the edge facing the next tab keeps the tighter [`ROW_RADIUS`], so the two tabs still read as
/// separate segments.
pub fn segmented_tab(
    appearance: Appearance,
    selected: bool,
    ends: Ends,
    end_radius: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    let (left, right) = match ends {
        Ends::None => (ROW_RADIUS, ROW_RADIUS),
        Ends::Left => (end_radius, ROW_RADIUS),
        Ends::Right => (ROW_RADIUS, end_radius),
        Ends::Both => (end_radius, end_radius),
    };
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
                radius: iced::border::Radius {
                    top_left: left,
                    bottom_left: left,
                    top_right: right,
                    bottom_right: right,
                },
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// Which outer corners of an icon button are fully rounded, so the end buttons of a well follow
/// its capsule shape. Inner corners keep the usual [`ICON_BUTTON_RADIUS`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ends {
    None,
    Left,
    Right,
    Both,
}

const ICON_BUTTON_RADIUS: f32 = 6.0;

/// A borderless, square icon button for the toolbar (sidebar toggle,
/// inspector toggle, share). Picks up a faint fill on hover/press so it
/// reads as interactive without looking like a bordered form control.
pub fn icon_button(
    appearance: Appearance,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    icon_button_ends(appearance, active, Ends::None, 0.0)
}

/// [`icon_button`] whose `ends` corners are rounded by `end_radius` (half the button's height
/// makes them follow a capsule well).
pub fn icon_button_ends(
    appearance: Appearance,
    active: bool,
    ends: Ends,
    end_radius: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    let (left, right) = match ends {
        Ends::None => (ICON_BUTTON_RADIUS, ICON_BUTTON_RADIUS),
        Ends::Left => (end_radius, ICON_BUTTON_RADIUS),
        Ends::Right => (ICON_BUTTON_RADIUS, end_radius),
        Ends::Both => (end_radius, end_radius),
    };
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
                radius: iced::border::Radius {
                    top_left: left,
                    bottom_left: left,
                    top_right: right,
                    bottom_right: right,
                },
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

#[cfg(test)]
mod is_dark_tests {
    use super::*;

    #[test]
    fn only_the_light_themes_are_light() {
        assert!(!is_dark(Appearance::LINEN));
        assert!(!is_dark(Appearance::PAPER));
        assert!(is_dark(Appearance::SLATE));
        assert!(is_dark(Appearance::HARBOR));
        assert!(is_dark(Appearance::NIGHTFALL));
    }
}

#[cfg(test)]
mod toast_contrast_tests {
    use super::*;

    const APPEARANCES: [Appearance; 5] = [
        Appearance::SLATE,
        Appearance::HARBOR,
        Appearance::NIGHTFALL,
        Appearance::LINEN,
        Appearance::PAPER,
    ];

    /// Sum of per-channel differences, 0.0..=3.0; a proxy for how visually distinct two colors
    /// are, since this crate carries no perceptual color-distance helper of its own.
    fn channel_distance(a: Color, b: Color) -> f32 {
        (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
    }

    /// The toast's fill must read as its own card against the preview pane it floats over
    /// (`surface`), in every built-in appearance (issue #126 — it used to blend in).
    #[test]
    fn the_toast_fill_stands_out_from_the_surface_behind_it() {
        for appearance in APPEARANCES {
            let distance =
                channel_distance(toast_background(appearance), colors(appearance).surface);
            assert!(
                distance > 0.15,
                "{:?}: toast fill too close to surface ({distance})",
                appearance.kind
            );
        }
    }

    /// The ring leans further toward the accent than the plain border color, in every
    /// appearance, so it reads as a deliberate accent-colored edge rather than a neutral one.
    #[test]
    fn the_toast_ring_leans_toward_the_accent() {
        for appearance in APPEARANCES {
            let c = colors(appearance);
            let ring = mix(c.border, c.accent, 0.55);
            let ring_to_accent = channel_distance(ring, c.accent);
            let border_to_accent = channel_distance(c.border, c.accent);
            assert!(
                ring_to_accent < border_to_accent,
                "{:?}: ring {ring:?} no closer to accent {:?} than plain border {:?}",
                appearance.kind,
                c.accent,
                c.border
            );
        }
    }
}

#[cfg(test)]
mod accent_card_tests {
    use super::*;

    const KINDS: [AppearanceKind; 5] = [
        AppearanceKind::Slate,
        AppearanceKind::Harbor,
        AppearanceKind::Nightfall,
        AppearanceKind::Linen,
        AppearanceKind::Paper,
    ];

    fn appearance(kind: AppearanceKind, gradient: GradientConfig) -> Appearance {
        let mut a = Appearance::from_config(&Config::default(), kind).unwrap();
        a.gradient = gradient;
        a
    }

    fn fill() -> GradientConfig {
        GradientConfig {
            style: GradientStyle::Fill,
            ..GradientConfig::DEFAULT
        }
    }

    fn linear(style: container::Style) -> Linear {
        let Some(Background::Gradient(Gradient::Linear(g))) = style.background else {
            panic!("expected a linear gradient background");
        };
        g
    }

    #[test]
    fn border_is_the_default_style_at_45_degrees() {
        assert_eq!(GradientConfig::default().style, GradientStyle::Border);
        assert_eq!(GradientConfig::default().angle, 45.0);
    }

    #[test]
    fn border_style_ring_fades_to_accent_at_both_ends() {
        for kind in KINDS {
            let a = appearance(kind, GradientConfig::DEFAULT);
            let c = colors(a);
            let flat = card_inner_border(&c);
            let g = linear(accent_card(a));
            let stops: Vec<_> = g.stops.iter().flatten().collect();
            assert_eq!(stops.len(), 4, "{kind:?}");
            let (first, last) = (stops[0], stops[3]);
            assert_eq!((first.offset, last.offset), (0.0, 1.0));
            assert_eq!(first.color, last.color, "{kind:?}: ends match");
            assert_ne!(first.color, flat, "{kind:?}: ends are tinted");
            assert_eq!(stops[1].color, flat);
            assert_eq!(stops[2].color, flat);
            // The tint moves the border toward the accent, never past it.
            for (t, b, ac) in [
                (first.color.r, flat.r, c.accent.r),
                (first.color.g, flat.g, c.accent.g),
                (first.color.b, flat.b, c.accent.b),
            ] {
                assert!(t >= b.min(ac) - 1e-4 && t <= b.max(ac) + 1e-4, "{kind:?}");
            }
        }
    }

    #[test]
    fn border_style_inner_card_is_flat_surface_with_a_concentric_radius() {
        let a = appearance(AppearanceKind::Slate, GradientConfig::DEFAULT);
        let inner = accent_card_inner(a);
        assert_eq!(inner.background, Some(Background::Color(colors(a).surface)));
        assert_eq!(accent_card_ring(a), CARD_BORDER);
        assert_eq!(
            inner.border.radius,
            (accent_card(a).border.radius.top_left - accent_card_ring(a)).into()
        );
        assert_eq!(inner.border.width, 0.0);
    }

    #[test]
    fn glow_is_a_faint_accent_halo_scaled_by_strength() {
        let a = appearance(AppearanceKind::Slate, GradientConfig::DEFAULT);
        let glow = accent_card(a).shadow;
        assert_eq!(glow.offset, iced::Vector::ZERO);
        assert!(
            glow.blur_radius > 0.0 && glow.blur_radius <= 8.0,
            "a few pixels"
        );
        assert_eq!(glow.color.r, colors(a).accent.r);
        assert!(glow.color.a > 0.0 && glow.color.a <= 0.3, "subtle");

        let off = appearance(
            AppearanceKind::Slate,
            GradientConfig {
                glow: 0.0,
                ..GradientConfig::DEFAULT
            },
        );
        assert_eq!(accent_card(off).shadow.color.a, 0.0);
    }

    #[test]
    fn fill_style_fades_from_flat_surface_to_accent_tint() {
        for kind in KINDS {
            let a = appearance(kind, fill());
            let c = colors(a);
            let g = linear(accent_card(a));
            let stops: Vec<_> = g.stops.iter().flatten().collect();
            assert_eq!(stops.first().unwrap().color, c.surface, "{kind:?}");
            assert_eq!(stops.first().unwrap().offset, 0.0);
            assert_eq!(stops.last().unwrap().offset, 1.0);
            let bottom = stops.last().unwrap().color;
            assert_ne!(bottom, c.surface, "{kind:?}: end should be tinted");
            // Subtle: every channel stays within the mix fraction of the surface.
            for (b, s) in [
                (bottom.r, c.surface.r),
                (bottom.g, c.surface.g),
                (bottom.b, c.surface.b),
            ] {
                assert!(
                    (b - s).abs()
                        <= GradientConfig::DEFAULT.opacity * ACCENT_FILL_MIX_PER_OPACITY + 1e-4,
                    "{kind:?}: too strong"
                );
            }
        }
    }

    #[test]
    fn fill_style_keeps_the_shared_card_border_and_no_ring() {
        let a = appearance(AppearanceKind::Slate, fill());
        assert_eq!(accent_card(a).border, sidebar_card(a).border);
        assert_eq!(accent_card(a).shadow, iced::Shadow::default());
        assert_eq!(accent_card_ring(a), 0.0);
        assert_eq!(accent_card_inner(a).background, None);
    }

    #[test]
    fn angle_tilts_from_straight_down() {
        let straight = GradientConfig {
            angle: 0.0,
            ..GradientConfig::DEFAULT
        };
        assert!((gradient_angle(straight).0 - std::f32::consts::PI).abs() < 1e-6);
        let tilted = gradient_angle(GradientConfig::DEFAULT).0;
        assert!((tilted - std::f32::consts::PI * 0.75).abs() < 1e-6);
        let a = appearance(AppearanceKind::Slate, GradientConfig::DEFAULT);
        assert_eq!(linear(accent_card(a)).angle.0, tilted);
    }

    #[test]
    fn opacity_scales_how_far_the_ring_leans_toward_the_accent() {
        let ends = |opacity: f32| {
            let a = appearance(
                AppearanceKind::Slate,
                GradientConfig {
                    opacity,
                    ..GradientConfig::DEFAULT
                },
            );
            linear(accent_card(a)).stops[0].unwrap().color
        };
        let c = colors(appearance(AppearanceKind::Slate, GradientConfig::DEFAULT));
        assert_eq!(ends(0.0), card_inner_border(&c));
        assert_eq!(
            ends(1.0),
            Color::from_rgb(c.accent.r, c.accent.g, c.accent.b)
        );
        let (low, high) = (ends(0.2), ends(0.8));
        assert!((low.g - c.border.g).abs() < (high.g - c.border.g).abs());
    }

    #[test]
    fn the_default_is_subtle() {
        const {
            assert!(GradientConfig::DEFAULT.opacity <= 0.4);
            assert!(GradientConfig::DEFAULT.glow <= 0.5);
        }
    }

    #[test]
    fn sanitized_clamps_the_unit_values_and_replaces_a_non_finite_angle() {
        let wild = GradientConfig {
            style: GradientStyle::Fill,
            angle: f32::NAN,
            opacity: -3.0,
            glow: 9.0,
        };
        let s = wild.sanitized();
        assert_eq!(s.angle, GradientConfig::DEFAULT.angle);
        assert_eq!(s.opacity, 0.0);
        assert_eq!(s.glow, 1.0);
        assert_eq!(s.style, GradientStyle::Fill);
        let nan = GradientConfig {
            opacity: f32::NAN,
            ..GradientConfig::DEFAULT
        };
        assert_eq!(nan.sanitized().opacity, GradientConfig::DEFAULT.opacity);
    }

    #[test]
    fn gradient_table_parses_from_config() {
        let config: Config = toml::from_str(
            "[theme.gradient]\nstyle = \"fill\"\nangle = 20.0\nopacity = 0.6\nglow = 0.5\n",
        )
        .unwrap();
        let a = Appearance::from_config(&config, AppearanceKind::Slate).unwrap();
        assert_eq!(
            a.gradient,
            GradientConfig {
                style: GradientStyle::Fill,
                angle: 20.0,
                opacity: 0.6,
                glow: 0.5
            }
        );
        let default: Config = toml::from_str("").unwrap();
        let a = Appearance::from_config(&default, AppearanceKind::Slate).unwrap();
        assert_eq!(a.gradient, GradientConfig::DEFAULT);
    }

    #[test]
    fn mix_interpolates_channels() {
        let m = mix(Color::BLACK, Color::WHITE, 0.25);
        assert!((m.r - 0.25).abs() < 1e-6 && (m.g - 0.25).abs() < 1e-6);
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
        let config = load("[theme]\nappearance = 'paper'\n[theme.paper]\nfile_icon = '#123456'\n");
        let active = Appearance::from_config(&config, AppearanceKind::Slate).unwrap();
        assert_eq!(active.kind, AppearanceKind::Paper);
        assert_eq!(active.colors.file_icon, Color::from_rgb8(0x12, 0x34, 0x56));
        assert_eq!(active.colors.background, PAPER.background);
    }

    #[test]
    fn nightfall_and_harbor_choices_load_their_palettes_and_overrides() {
        let config =
            load("[theme]\nappearance = 'nightfall'\n[theme.nightfall]\naccent = '#123456'\n");
        let nightfall = Appearance::from_config(&config, AppearanceKind::Paper).unwrap();
        assert_eq!(nightfall.kind, AppearanceKind::Nightfall);
        assert_eq!(nightfall.colors.accent, Color::from_rgb8(0x12, 0x34, 0x56));

        let config = load("[theme]\nappearance = 'harbor'\n");
        let harbor = Appearance::from_config(&config, AppearanceKind::Slate).unwrap();
        assert_eq!(harbor.kind, AppearanceKind::Harbor);
        assert_eq!(harbor.colors.background, HARBOR.background);
    }

    #[test]
    fn invalid_inactive_palette_is_reported() {
        let config = load("[theme]\nappearance = 'paper'\n[theme.slate]\naccent = 'red'\n");
        assert!(
            Appearance::from_config(&config, AppearanceKind::Paper)
                .unwrap_err()
                .to_string()
                .contains("theme.slate.accent")
        );
    }
}
