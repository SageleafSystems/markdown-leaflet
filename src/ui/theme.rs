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
use iced::{Background, Border, Color, Gradient, Radians};

/// Which palette is active. Detected once at launch from the
/// OS setting (see `app::detect_appearance`); the app does not currently
/// watch for the OS setting changing underneath it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceKind {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct Appearance {
    pub kind: AppearanceKind,
    pub colors: Colors,
    pub gradient: GradientConfig,
}

impl Appearance {
    pub const DARK: Self = Self {
        kind: AppearanceKind::Dark,
        colors: DARK,
        gradient: GradientConfig::DEFAULT,
    };
    pub const LIGHT: Self = Self {
        kind: AppearanceKind::Light,
        colors: LIGHT,
        gradient: GradientConfig::DEFAULT,
    };

    /// Resolves the configured appearance, applying user palette overrides.
    /// Both selectable palettes are validated, including the inactive one.
    pub fn from_config(config: &Config, system: AppearanceKind) -> Result<Self, ThemeError> {
        let kind = match config.theme.appearance {
            AppearanceChoice::System => system,
            AppearanceChoice::Light => AppearanceKind::Light,
            AppearanceChoice::Dark => AppearanceKind::Dark,
        };
        let parsed = config.theme.parse()?;
        let (mut active, overrides) = match kind {
            AppearanceKind::Light => (Self::LIGHT, parsed.light),
            AppearanceKind::Dark => (Self::DARK, parsed.dark),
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
    /// foreground must remain legible against the active accent fill.
    pub on_accent: Color,
    pub danger: Color,
    pub warning: Color,
    pub resize: Color,
    pub file_icon: Color,
    pub folder_icon: Color,
    pub utility_icon: Color,
    /// The file nav's per-file git gutter, staged (left) slot (STORY-077). Its own role, not
    /// `accent` — a user who sets `accent` to a non-green color should not also recolor the
    /// gutter's "staged" meaning.
    pub git_staged: Color,
    /// The file nav's per-file git gutter, unstaged (right) slot (STORY-077).
    pub git_unstaged: Color,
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
            utility_icon,
            git_staged,
            git_unstaged
        );
    }
}

/// Charcoal surfaces with the bright green accent from the dark reference.
const DARK: Colors = Colors {
    background: Color::from_rgb8(0x15, 0x15, 0x15),
    surface: Color::from_rgb8(0x1b, 0x1b, 0x1b),
    surface_alt: Color::from_rgb8(0x30, 0x30, 0x30),
    border: Color::from_rgb8(0x3b, 0x3b, 0x3b),
    text: Color::from_rgb8(0xf3, 0xf3, 0xf3),
    text_muted: Color::from_rgb8(0xab, 0xab, 0xab),
    accent: Color::from_rgb8(0xa6, 0xff, 0x00),
    on_accent: Color::from_rgb8(0x15, 0x15, 0x15),
    danger: Color::from_rgb8(0xff, 0x6b, 0x6b),
    warning: Color::from_rgb8(0xef, 0xba, 0x55),
    resize: Color::from_rgb8(0xff, 0x9f, 0x43),
    file_icon: Color::from_rgb8(0x81, 0xb8, 0xeb),
    folder_icon: Color::from_rgb8(0xed, 0xbb, 0x67),
    utility_icon: Color::from_rgb8(0xa6, 0xff, 0x00),
    git_staged: Color::from_rgb8(0x4c, 0xcd, 0x6a),
    git_unstaged: Color::from_rgb8(0xff, 0x6b, 0x6b),
};

/// Cool canvas, white cards, and green accent from the HTML prototype.
const LIGHT: Colors = Colors {
    background: Color::from_rgb8(0xe3, 0xe7, 0xed),
    surface: Color::from_rgb8(0xff, 0xff, 0xff),
    surface_alt: Color::from_rgb8(0xf1, 0xf3, 0xf6),
    border: Color::from_rgb8(0xc6, 0xc9, 0xd0),
    text: Color::from_rgb8(0x1b, 0x1f, 0x27),
    text_muted: Color::from_rgb8(0x6b, 0x72, 0x80),
    accent: Color::from_rgb8(0x2f, 0x9e, 0x58),
    on_accent: Color::from_rgb8(0xff, 0xff, 0xff),
    danger: Color::from_rgb8(0xd9, 0x2d, 0x20),
    warning: Color::from_rgb8(0xb5, 0x47, 0x08),
    resize: Color::from_rgb8(0xc2, 0x41, 0x0c),
    file_icon: Color::from_rgb8(0x25, 0x63, 0xeb),
    folder_icon: Color::from_rgb8(0xb4, 0x53, 0x09),
    utility_icon: Color::from_rgb8(0x2f, 0x9e, 0x58),
    git_staged: Color::from_rgb8(0x1a, 0x7f, 0x37),
    git_unstaged: Color::from_rgb8(0xd9, 0x2d, 0x20),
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
        AppearanceKind::Light => "Light",
        AppearanceKind::Dark => "Dark",
    };
    iced::Theme::custom(name.to_string(), palette(appearance))
}

/// The shared recessed surface behind a gutter's content card and optional git card.
pub fn sidebar_well(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        border: Border {
            color: c.border,
            width: CARD_BORDER,
            radius: (CARD_RADIUS + crate::layout::spacing::GAP).into(),
        },
        ..container::Style::default()
    }
}

/// Recess dark gutter cards into the surrounding window. Light themes keep
/// their bright card surface so the same treatment does not look dirty.
fn gutter_card_surface(appearance: Appearance) -> Color {
    let surface = colors(appearance).surface;
    if is_dark(appearance) {
        darken(surface, 0.30)
    } else {
        surface
    }
}

/// A dark edge separates recessed cards from the surrounding well.
fn card_inner_border(appearance: Appearance) -> Color {
    let c = colors(appearance);
    if is_dark(appearance) {
        darken(c.background, 0.45)
    } else {
        darken(c.border, 0.20)
    }
}

/// A rounded sidebar card inside a [`sidebar_well`], shared by the file
/// list, outline, and document details.
pub fn sidebar_card(appearance: Appearance) -> container::Style {
    container::Style {
        background: Some(Background::Color(gutter_card_surface(appearance))),
        border: Border {
            color: card_inner_border(appearance),
            width: CARD_BORDER,
            radius: CARD_RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// Where an accent card's fill fade begins, as a fraction of its length. Above it the card is
/// the flat `surface`, so the file list's rows sit on the same fill as every other panel.
const ACCENT_FADE_START: f32 = 0.6;

/// How far the end of the `fill` style's fade leans toward the accent per unit of opacity.
/// A whole fill needs less tint than a 1px border to be noticed, and a small share keeps every
/// row's contrast unchanged.
const ACCENT_FILL_MIX_PER_OPACITY: f32 = 0.2;

/// The solid border picks up a restrained share of the configured accent.
const ACCENT_BORDER_MIX_PER_OPACITY: f32 = 0.18;

/// The card's corner radius follows the well's curve across its 8px inset.
pub const CARD_RADIUS: f32 = 18.0;

/// The card's border width.
const CARD_BORDER: f32 = 1.0;

/// The gradient's angle in iced's terms, where 180° runs straight down; the tilt leans it toward
/// the bottom right.
fn gradient_angle(settings: GradientConfig) -> Radians {
    Radians(std::f32::consts::PI - settings.angle.to_radians())
}

/// A gutter card with a uniform border in the default [`GradientStyle::Border`].
/// [`GradientStyle::Fill`] retains the optional fade across the card's surface.
pub fn accent_card(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let settings = appearance.gradient;
    match settings.style {
        GradientStyle::Fill => {
            let tint = mix(
                gutter_card_surface(appearance),
                c.accent,
                settings.opacity * ACCENT_FILL_MIX_PER_OPACITY,
            );
            let gradient = Linear::new(gradient_angle(settings))
                .add_stop(0.0, gutter_card_surface(appearance))
                .add_stop(ACCENT_FADE_START, gutter_card_surface(appearance))
                .add_stop(1.0, tint);
            container::Style {
                background: Some(Background::Gradient(Gradient::Linear(gradient))),
                ..sidebar_card(appearance)
            }
        }
        GradientStyle::Border => container::Style {
            border: Border {
                color: if is_dark(appearance) {
                    card_inner_border(appearance)
                } else {
                    mix(
                        card_inner_border(appearance),
                        c.accent,
                        settings.opacity * ACCENT_BORDER_MIX_PER_OPACITY,
                    )
                },
                ..sidebar_card(appearance).border
            },
            ..sidebar_card(appearance)
        },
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

/// The folder tab strip's own background and bottom divider (STORY-018.04, doc-008 variant A):
/// a window-wide bar above the toolbar, shown only while 2+ folders are open.
pub fn folder_tab_strip(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        background: Some(Background::Color(c.background)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

/// Radius of a folder tab's outer (top) corners, following the window strip's own look rather
/// than [`CONTROL_END_RADIUS`]'s tighter control radius.
const FOLDER_TAB_RADIUS: f32 = 8.0;

/// A tab in the folder tab strip (STORY-018.04): the active tab reads as part of the toolbar
/// sitting just below it -- a flat-topped card in the toolbar's own surface color, bordered on
/// every side but the bottom so it visually fuses with the toolbar there. An inactive tab is
/// transparent, with a faint hover fill, and dimmer text, the same contrast `sidebar_row` and
/// `segmented_tab` use for their own unselected state.
pub fn folder_tab(
    appearance: Appearance,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let (background, border_color) = if active {
            (c.surface, c.border)
        } else if matches!(status, button::Status::Hovered) {
            (c.surface_alt, Color::TRANSPARENT)
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active { c.text } else { c.text_muted },
            border: Border {
                color: border_color,
                width: 1.0,
                radius: iced::border::Radius {
                    top_left: FOLDER_TAB_RADIUS,
                    top_right: FOLDER_TAB_RADIUS,
                    bottom_left: 0.0,
                    bottom_right: 0.0,
                },
            },
            ..button::Style::default()
        }
    }
}

/// A folder tab's own close button (STORY-018.04): a faint hover fill, same contrast every
/// other borderless icon button in the app uses (`search_clear_button`, `icon_button`). The
/// glyph itself is a plain SVG tint, chosen by the caller (dim on an inactive tab, full on the
/// active one) rather than by this style -- an SVG icon's color is baked in at construction, not
/// reactive to a button's hover status the way `text_color` is for text. That leaves out doc-008's
/// "close button... on hover [of the tab]" nuance (the × stays equally dim on hover as at rest,
/// just with a background now under it); tracking every tab's own hover state to light the glyph
/// up too would need app state this task's scope doesn't call for.
pub fn folder_tab_close(
    appearance: Appearance,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    move |_theme, status| {
        let background = if matches!(status, button::Status::Hovered) {
            c.border
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(background)),
            border: Border {
                radius: ROW_RADIUS.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// The small dot marking a folder tab's unsaved changes (STORY-018.04 AC#2), in the warning
/// color -- the same role the editor's own "Editing · Unsaved" footer label and frontmatter
/// warning icon use.
pub fn dirty_dot(appearance: Appearance) -> container::Style {
    container::Style {
        background: Some(Background::Color(colors(appearance).warning)),
        border: Border {
            radius: 3.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Radius of the outer corners on buttons and tabs inside a control well.
pub const CONTROL_END_RADIUS: f32 = 8.0;

/// A recessed well behind a cluster of toolbar or gutter-header icon buttons.
/// Its corners follow the inset buttons.
pub fn icon_well(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let (background, border) = if is_dark(appearance) {
        (c.surface_alt, c.border)
    } else {
        (
            Color {
                a: 0.5,
                ..darken(c.surface, 0.12)
            },
            Color {
                a: 0.5,
                ..darken(c.surface, 0.3)
            },
        )
    };
    container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: border,
            width: crate::layout::spacing::WELL_BORDER,
            radius: (CONTROL_END_RADIUS + crate::layout::spacing::WELL_INSET).into(),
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

/// Slightly dims everything behind a dialog. Dark surfaces need more to read as dimmed.
pub fn dialog_scrim(appearance: Appearance) -> container::Style {
    let alpha = if is_dark(appearance) { 0.45 } else { 0.25 };
    container::Style {
        background: Some(Background::Color(Color {
            a: alpha,
            ..Color::BLACK
        })),
        ..container::Style::default()
    }
}

/// Overlays a 2px accent ring on `style`'s existing border when `focused`, for a dialog button
/// that Tab has moved the keyboard to (`Dialog::DiscardEditChanges`): `iced` buttons aren't
/// focusable, so this stands in for a real focus ring. A button already filled with the accent
/// would swallow the ring, so it inverts instead: `on_accent` fill, accent label and ring.
pub fn with_focus_ring(
    style: impl Fn(&iced::Theme, button::Status) -> button::Style,
    appearance: Appearance,
    focused: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let c = colors(appearance);
    let accent = c.accent;
    move |theme, status| {
        let mut base = style(theme, status);
        if focused {
            if base.text_color == c.on_accent {
                base.background = Some(Background::Color(c.on_accent));
                base.text_color = accent;
            }
            base.border = Border {
                color: accent,
                width: 2.0,
                radius: base.border.radius,
            };
        }
        base
    }
}

/// The same accent ring for a control `with_focus_ring` can't style (a checkbox), drawn around
/// the container that wraps it.
pub fn focus_outline(appearance: Appearance, focused: bool) -> container::Style {
    let color = if focused {
        colors(appearance).accent
    } else {
        Color::TRANSPARENT
    };
    container::Style {
        border: Border {
            color,
            width: 2.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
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

/// How opaque the drag-ghost preview is (STORY-075): less than fully opaque so it reads as a
/// "copy following the cursor" rather than a second real row, the same achievable-subset-of-glass
/// compromise `MENU_POPUP_ALPHA` below already uses, since iced 0.14 has no backdrop blur.
const DRAG_GHOST_ALPHA: f32 = 0.85;

/// The small floating preview of the row being dragged, shown beside the cursor (STORY-075).
pub fn drag_ghost_panel(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    container::Style {
        text_color: Some(Color {
            a: DRAG_GHOST_ALPHA,
            ..c.text
        }),
        background: Some(Background::Color(Color {
            a: DRAG_GHOST_ALPHA,
            ..c.surface_alt
        })),
        border: Border {
            color: Color {
                a: DRAG_GHOST_ALPHA,
                ..c.border
            },
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow {
            color: Color {
                a: 0.18,
                ..Color::BLACK
            },
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..container::Style::default()
    }
}

/// The menu popup's corner radius.
pub const MENU_POPUP_RADIUS: f32 = 8.0;

/// How opaque the menu popup surface is (TASK-047 — the design draft calls for a glass
/// panel over a real `backdrop-filter: blur()`; iced 0.14 has no backdrop-blur
/// primitive, only `Shadow::blur_radius` for drop shadows, so this alpha is the
/// achievable subset of that effect: the popup blends with whatever is drawn
/// beneath it in the same frame rather than rendering fully opaque. It stays
/// high enough that row text and icons keep full contrast against it).
const MENU_POPUP_ALPHA: f32 = 0.96;

/// A flat, translucent menu surface with a clear edge against the window.
pub fn menu_popup(appearance: Appearance) -> container::Style {
    let c = colors(appearance);
    let base = if is_dark(appearance) {
        lighten(c.surface, 0.14)
    } else {
        darken(c.surface, 0.02)
    };
    let fill = Color {
        a: MENU_POPUP_ALPHA,
        ..base
    };
    container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            color: if is_dark(appearance) {
                lighten(c.border, 0.20)
            } else {
                darken(c.border, 0.12)
            },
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

/// The hovered/pressed menu row's own corner radius — [`MENU_POPUP_RADIUS`]
/// minus the panel's padding would collide with the panel's own rounding, so
/// this is a smaller, independent radius matching the prototype's chip shape.
const MENU_CHIP_RADIUS: f32 = 5.0;

/// A hovered or pressed menu row uses a flat fill and visible border.
fn menu_chip(appearance: Appearance) -> button::Style {
    let c = colors(appearance);
    let base = if is_dark(appearance) {
        lighten(c.surface_alt, 0.12)
    } else {
        darken(c.surface_alt, 0.03)
    };
    button::Style {
        background: Some(Background::Color(base)),
        text_color: c.text,
        border: Border {
            color: if is_dark(appearance) {
                lighten(c.border, 0.26)
            } else {
                darken(c.border, 0.08)
            },
            width: 1.0,
            radius: MENU_CHIP_RADIUS.into(),
        },
        ..button::Style::default()
    }
}

/// A hovered or pressed destructive row (e.g. Move to Trash): color only —
/// `danger` text/icon over a `danger`-tinted flat fill — never the raised
/// chip, so a destructive row stays distinguished by color alone and never
/// gains the extra border or weight a selection chip carries (design draft, AC5).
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

/// A [`sidebar_row`]-style tab in a segmented control: the outer edge is
/// rounded to `end_radius` to follow the well's curve;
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

/// Which outer corners of an icon button follow the well's rounded shape. Inner corners keep the
/// usual [`ICON_BUTTON_RADIUS`].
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

/// [`icon_button`] whose `ends` corners are rounded by `end_radius` to follow the well.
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
    fn light_and_dark_palettes_have_expected_brightness() {
        assert!(!is_dark(Appearance::LIGHT));
        assert!(is_dark(Appearance::DARK));
    }
}

#[cfg(test)]
mod toast_contrast_tests {
    use super::*;

    const APPEARANCES: [Appearance; 2] = [Appearance::LIGHT, Appearance::DARK];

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

    const KINDS: [AppearanceKind; 2] = [AppearanceKind::Light, AppearanceKind::Dark];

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
    fn border_style_has_one_color_and_a_flat_card_surface() {
        for kind in KINDS {
            let a = appearance(kind, GradientConfig::DEFAULT);
            let card = accent_card(a);
            assert_eq!(card.background, sidebar_card(a).background, "{kind:?}");
            assert_eq!(card.border.width, CARD_BORDER, "{kind:?}");
            assert_eq!(
                card.border.radius,
                sidebar_card(a).border.radius,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn gutter_well_keeps_its_shade_and_cards_have_a_dark_edge() {
        let a = appearance(AppearanceKind::Dark, GradientConfig::DEFAULT);
        let Some(Background::Color(well)) = sidebar_well(a).background else {
            panic!("expected flat well fill");
        };
        let Some(Background::Color(card)) = accent_card(a).background else {
            panic!("expected flat card fill");
        };
        assert_eq!(well, colors(a).surface_alt);
        assert!(well.r > card.r, "well must contrast with card");
        assert!(accent_card(a).border.color.r < card.r, "dark card edge");
        assert_eq!(sidebar_card(a).border.color, card_inner_border(a));
        assert_eq!(sidebar_well(a).border.width, 1.0);
        assert_eq!(accent_card(a).border.radius.top_left, CARD_RADIUS);
        assert_eq!(
            sidebar_well(a).border.radius.top_left,
            CARD_RADIUS + crate::layout::spacing::GAP
        );
    }

    #[test]
    fn dark_button_group_well_is_visible_in_toolbar_and_gutter_headers() {
        let dark = appearance(AppearanceKind::Dark, GradientConfig::DEFAULT);
        let light = appearance(AppearanceKind::Light, GradientConfig::DEFAULT);
        let Some(Background::Color(fill)) = icon_well(dark).background else {
            panic!("expected flat button-group well");
        };
        assert_eq!(fill, colors(dark).surface_alt);
        assert_eq!(fill.a, 1.0);
        assert_eq!(icon_well(dark).border.color, colors(dark).border);
        assert!(fill.r > colors(dark).surface.r);
        assert!(matches!(
            icon_well(light).background,
            Some(Background::Color(_))
        ));
    }

    #[test]
    fn gutter_cards_have_no_shadow_in_either_style_or_appearance() {
        for kind in KINDS {
            for gradient in [GradientConfig::DEFAULT, fill()] {
                let a = appearance(kind, gradient);
                assert_eq!(sidebar_card(a).shadow, iced::Shadow::default());
                assert_eq!(accent_card(a).shadow, iced::Shadow::default());
            }
        }
    }

    #[test]
    fn menus_have_flat_fills_and_visible_borders() {
        for kind in KINDS {
            let a = appearance(kind, GradientConfig::DEFAULT);
            let popup = menu_popup(a);
            let chip = menu_chip(a);
            assert!(matches!(popup.background, Some(Background::Color(_))));
            assert!(matches!(chip.background, Some(Background::Color(_))));
            assert_eq!(popup.border.width, 1.0);
            assert_eq!(chip.border.width, 1.0);
            assert_ne!(popup.border.color, colors(a).surface);
            assert_eq!(chip.shadow, iced::Shadow::default());
        }
    }

    #[test]
    fn fill_style_fades_from_flat_surface_to_accent_tint() {
        for kind in KINDS {
            let a = appearance(kind, fill());
            let g = linear(accent_card(a));
            let stops: Vec<_> = g.stops.iter().flatten().collect();
            let surface = gutter_card_surface(a);
            assert_eq!(stops.first().unwrap().color, surface, "{kind:?}");
            assert_eq!(stops.first().unwrap().offset, 0.0);
            assert_eq!(stops.last().unwrap().offset, 1.0);
            let bottom = stops.last().unwrap().color;
            assert_ne!(bottom, surface, "{kind:?}: end should be tinted");
            // Subtle: every channel stays within the mix fraction of the surface.
            for (b, s) in [
                (bottom.r, surface.r),
                (bottom.g, surface.g),
                (bottom.b, surface.b),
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
    fn fill_style_keeps_the_shared_card_border() {
        let a = appearance(AppearanceKind::Dark, fill());
        assert_eq!(accent_card(a).border, sidebar_card(a).border);
        assert_eq!(accent_card(a).shadow, iced::Shadow::default());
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
        assert_eq!(
            linear(accent_card(appearance(
                AppearanceKind::Dark,
                GradientConfig {
                    style: GradientStyle::Fill,
                    ..GradientConfig::DEFAULT
                }
            )))
            .angle
            .0,
            tilted
        );
    }

    #[test]
    fn opacity_scales_the_uniform_border_tint() {
        let edge = |kind: AppearanceKind, opacity: f32| {
            let a = appearance(
                kind,
                GradientConfig {
                    opacity,
                    ..GradientConfig::DEFAULT
                },
            );
            accent_card(a).border.color
        };
        let c = colors(appearance(AppearanceKind::Light, GradientConfig::DEFAULT));
        assert_eq!(
            edge(AppearanceKind::Light, 0.0),
            card_inner_border(appearance(AppearanceKind::Light, GradientConfig::DEFAULT))
        );
        assert_eq!(
            edge(AppearanceKind::Light, 1.0),
            mix(
                card_inner_border(appearance(AppearanceKind::Light, GradientConfig::DEFAULT)),
                c.accent,
                0.18
            )
        );
        let (low, high) = (
            edge(AppearanceKind::Light, 0.2),
            edge(AppearanceKind::Light, 0.8),
        );
        assert!((low.g - c.border.g).abs() < (high.g - c.border.g).abs());
        assert_eq!(
            edge(AppearanceKind::Dark, 0.0),
            edge(AppearanceKind::Dark, 1.0)
        );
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
        let a = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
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
        let a = Appearance::from_config(&default, AppearanceKind::Dark).unwrap();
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
        let config = load("[theme]\nappearance = 'light'\n[theme.light]\nfile_icon = '#123456'\n");
        let active = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
        assert_eq!(active.kind, AppearanceKind::Light);
        assert_eq!(active.colors.file_icon, Color::from_rgb8(0x12, 0x34, 0x56));
        assert_eq!(active.colors.background, LIGHT.background);
    }

    #[test]
    fn git_staged_and_git_unstaged_are_overridable_and_default_to_green_and_red() {
        let config = load(
            "[theme]\nappearance = 'light'\n[theme.light]\ngit_staged = '#00ff00'\ngit_unstaged = '#ff00ff'\n",
        );
        let active = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
        assert_eq!(active.colors.git_staged, Color::from_rgb8(0x00, 0xff, 0x00));
        assert_eq!(
            active.colors.git_unstaged,
            Color::from_rgb8(0xff, 0x00, 0xff)
        );
        assert_eq!(DARK.git_staged, Color::from_rgb8(0x4c, 0xcd, 0x6a));
        assert_eq!(DARK.git_unstaged, Color::from_rgb8(0xff, 0x6b, 0x6b));
        assert_eq!(LIGHT.git_staged, Color::from_rgb8(0x1a, 0x7f, 0x37));
        assert_eq!(LIGHT.git_unstaged, Color::from_rgb8(0xd9, 0x2d, 0x20));
    }

    #[test]
    fn legacy_appearance_names_select_the_new_palettes() {
        for name in ["slate", "harbor", "nightfall"] {
            let config = load(&format!("[theme]\nappearance = '{name}'\n"));
            let active = Appearance::from_config(&config, AppearanceKind::Light).unwrap();
            assert_eq!(active.kind, AppearanceKind::Dark);
            assert_eq!(active.colors.background, DARK.background);
        }
        for name in ["linen", "paper"] {
            let config = load(&format!("[theme]\nappearance = '{name}'\n"));
            let active = Appearance::from_config(&config, AppearanceKind::Dark).unwrap();
            assert_eq!(active.kind, AppearanceKind::Light);
            assert_eq!(active.colors.background, LIGHT.background);
        }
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
