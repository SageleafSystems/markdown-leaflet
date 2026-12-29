// SPDX-License-Identifier: GPL-3.0-or-later
//! The `iced` application: state, messages, transitions (`update`), and rendering (`view`).

use crate::layout::{breakpoint, spacing};
use crate::ui::theme;

const SEARCH_INPUT: &str = "folder-search";
/// The source editor's widget id (issue #84), so `StartEdit` can request focus for it directly
/// — without this, the focused-widget-only key handling `text_editor` uses would silently drop
/// every keystroke.
const DOCUMENT_EDITOR: &str = "document-editor";
const FIND_INPUT: &str = "document-find";
const NEW_ITEM_INPUT: &str = "new-item-name";
const EXCLUDE_INPUT: &str = "exclude-pattern-input";
const EXCLUDE_LIST: &str = "exclude-pattern-list";
const GIT_COMMIT_INPUT: &str = "git-commit-message";
/// The scrolling list of whichever read-only dialog is open.
const DIALOG_SCROLL: &str = "dialog-list";
const RELOAD_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(600);
const FOLDER_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(3);
const NAV_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(160);
/// How long a content search (task #33) waits after the last keystroke before reading files off
/// disk — longer than `NAV_DEBOUNCE` since it does real I/O per file, not just an in-memory match.
const CONTENT_SEARCH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(250);
const ICON_SIZE: f32 = 16.0;
/// Multiplier for toolbar, navigation, menus, and panel text. Markdown content keeps its own scale.
const CHROME_FONT_SCALE: f32 = 1.12;
const fn chrome_size(base: f32) -> f32 {
    base * CHROME_FONT_SCALE
}

/// Height every control in the toolbar's primary row, and in a gutter's header row, is fixed to
/// — an icon button's own height. Controls there share `CONTROL_PAD_V`, but the ones with
/// taller intrinsic content (the search field, a `pick_list`) would otherwise settle to their
/// own, taller natural height, which is what let the search pill poke past the toolbar's border
/// and look vertically off against its neighbors. Fixing every control to this one height,
/// rather than leaving each to its own tallest content, is also what keeps a control that moves
/// between the toolbar and a header (the gutter toggle) landing at the identical pixel either
/// way: the two rows can use `Alignment::Start` (see `State::toolbar`) and still match exactly,
/// because nothing in either is ever taller than this.
const TOOLBAR_CONTROL_HEIGHT: f32 = ICON_SIZE + spacing::CONTROL_PAD_V * 2.0;

/// How long the search field takes to expand over the title, and to settle back.
const SEARCH_EXPAND_DURATION: std::time::Duration = std::time::Duration::from_millis(180);
const SEARCH_COLLAPSE_DURATION: std::time::Duration = std::time::Duration::from_millis(180);

/// How long the accent border around the viewport takes to fade in or out when entering or
/// leaving Edit mode (issue #84).
const EDIT_BORDER_DURATION: std::time::Duration = std::time::Duration::from_millis(150);

mod message;
mod state;
mod subscription;
mod tab_park;
mod update;
mod view;
pub(crate) use update::Control;

pub(crate) use message::*;
pub(crate) use state::*;

pub fn run() -> iced::Result {
    tracing::info!(context = "window", "creating main window");
    let icon = app_icon();

    let mut app = iced::application(boot, State::update, State::view)
        .title(State::title)
        .theme(|state: &State| theme::theme(state.appearance))
        .subscription(State::subscription)
        .window(window_settings(icon))
        // The OS close button (and other close requests outside Cmd/Ctrl+Q) must go through
        // the same dirty-editing-session check Quit does, not exit unconditionally (issue
        // #115) — `Message::WindowCloseRequested` makes that decision instead.
        .exit_on_close_request(false);
    for face in crate::ui::fonts::BUNDLED {
        app = app.font(face);
    }
    // The window is set up at this point (iced creates it as the runtime starts, before running
    // `app.run()`'s event loop below); a detached child signals readiness here so its parent's
    // `process::launcher::spawn_detached` stops waiting (issue #83 §5.1). A no-op for every
    // other invocation (`signal_ready` only writes when the parent set the marker-file env var).
    crate::process::readiness::signal_ready();
    app.run()
}

/// Wayland has no window-icon API (winit only applies `icon` on X11), so
/// compositors there resolve the taskbar icon by matching an app id against
/// an installed `.desktop` file's basename instead. `PlatformSpecific` only
/// carries an `application_id` field on Linux, hence the `cfg`.
fn window_settings(icon: iced::window::Icon) -> iced::window::Settings {
    let settings = iced::window::Settings {
        icon: Some(icon),
        size: iced::Size::new(breakpoint::DEFAULT_WIDTH, breakpoint::DEFAULT_HEIGHT),
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    let settings = iced::window::Settings {
        platform_specific: iced::window::settings::PlatformSpecific {
            application_id: "markdown-leaflet".to_string(),
            ..settings.platform_specific
        },
        ..settings
    };
    settings
}

/// Builds the initial state and asks the window for its size, which `iced`
/// does not report until the first resize.
fn boot() -> (State, iced::Task<Message>) {
    let mut state = State::new();
    #[cfg(debug_assertions)]
    {
        state.error = State::demo_error();
        state.demo_toast();
        state.seed_tabs_from_env();
    }
    // Captured before deciding, so a saved session (STORY-018.06) can stash it as
    // `pending_launch` rather than opening it directly: `open_workspace_guarded`'s normal
    // rules (AC#4) only see every restored tab once `continue_session_restore`'s chain, not
    // this function, has finished adding them. Skipped entirely when debug seeding
    // (`seed_tabs_from_env`) already populated tabs, so it never competes with them.
    let open = if state.tabs.is_empty() {
        let launch_request = State::startup_request();
        match crate::domain::session::load() {
            Some((tabs, active)) => {
                state.pending_launch = launch_request;
                state.begin_session_restore(std::collections::VecDeque::from(tabs), active)
            }
            None => launch_request.map_or_else(iced::Task::none, |request| {
                state.request_open(request, ViewPolicy::ShowFiles)
            }),
        }
    } else {
        iced::Task::none()
    };
    let size = iced::window::oldest()
        .and_then(iced::window::size)
        .map(Message::WindowResized);
    // The requested startup size (`window_settings`) can be wider than a small display's
    // monitor; shrink it to fit once the real monitor size is known (STORY-059 AC#2). Most
    // displays need no change, so `fitted_window_size` returns `None` and this is a no-op.
    let fit_to_monitor = iced::window::oldest().and_then(|id| {
        iced::window::monitor_size(id).and_then(move |monitor| {
            fitted_window_size(monitor)
                .map_or_else(iced::Task::none, |size| iced::window::resize(id, size))
        })
    });
    (state, iced::Task::batch([open, size, fit_to_monitor]))
}

/// Space left clear of a monitor's edges when the requested startup size doesn't fit it, so
/// the window doesn't sit flush against a taskbar or dock. `monitor_size` reports the full
/// monitor, not the OS's usable work area, since winit has no cross-platform way to ask for
/// the latter.
const MONITOR_SAFETY_MARGIN: f32 = 48.0;

/// The smallest a shrunk startup window may go: the narrowest a gutter may still overlay the
/// preview at ([`breakpoint::OVERLAY_BELOW`]), and a height that keeps the toolbar, preview and
/// footer usable.
const MIN_FITTED_WIDTH: f32 = breakpoint::OVERLAY_BELOW;
const MIN_FITTED_HEIGHT: f32 = 480.0;

/// `None` when the requested startup size (`window_settings`) already fits `monitor`; otherwise
/// the largest size, no smaller than the floor above, that does.
fn fitted_window_size(monitor: iced::Size) -> Option<iced::Size> {
    let available_width = monitor.width - MONITOR_SAFETY_MARGIN;
    let available_height = monitor.height - MONITOR_SAFETY_MARGIN;
    if available_width >= breakpoint::DEFAULT_WIDTH
        && available_height >= breakpoint::DEFAULT_HEIGHT
    {
        return None;
    }
    Some(iced::Size::new(
        available_width.clamp(MIN_FITTED_WIDTH, breakpoint::DEFAULT_WIDTH),
        available_height.clamp(MIN_FITTED_HEIGHT, breakpoint::DEFAULT_HEIGHT),
    ))
}

// The icon is a compile-time asset; a decode failure is a build defect, caught by the test below.
#[allow(clippy::expect_used)]
fn app_icon() -> iced::window::Icon {
    let png = include_bytes!("../../assets/brand/markdown-leaflet-icon.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder
        .read_info()
        .expect("embedded app icon should decode");
    let mut pixels = vec![
        0;
        reader
            .output_buffer_size()
            .expect("embedded app icon should report an output buffer size")
    ];
    let frame = reader
        .next_frame(&mut pixels)
        .expect("embedded app icon should have a frame");
    assert_eq!(frame.color_type, png::ColorType::Rgba);
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);
    iced::window::icon::from_rgba(
        pixels[..frame.buffer_size()].to_vec(),
        frame.width,
        frame.height,
    )
    .expect("embedded app icon should contain valid RGBA pixels")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_app_icon_decodes() {
        let (pixels, size) = super::app_icon().into_raw();
        assert_eq!((size.width, size.height), (1024, 1024));
        assert_eq!(pixels.len(), 1024 * 1024 * 4);
    }

    #[test]
    fn a_monitor_that_fits_the_default_size_needs_no_resize() {
        let roomy = iced::Size::new(
            breakpoint::DEFAULT_WIDTH + MONITOR_SAFETY_MARGIN,
            breakpoint::DEFAULT_HEIGHT + MONITOR_SAFETY_MARGIN,
        );
        assert_eq!(fitted_window_size(roomy), None);
    }

    #[test]
    fn a_narrow_monitor_shrinks_the_window_to_fit_it() {
        let narrow = iced::Size::new(900.0, breakpoint::DEFAULT_HEIGHT + MONITOR_SAFETY_MARGIN);
        let fitted = fitted_window_size(narrow).expect("narrower than default");
        assert_eq!(fitted.width, 900.0 - MONITOR_SAFETY_MARGIN);
        assert_eq!(fitted.height, breakpoint::DEFAULT_HEIGHT);
    }

    #[test]
    fn a_tiny_monitor_never_shrinks_the_window_below_the_floor() {
        let tiny = iced::Size::new(500.0, 400.0);
        let fitted = fitted_window_size(tiny).expect("smaller than default");
        assert_eq!(fitted.width, MIN_FITTED_WIDTH);
        assert_eq!(fitted.height, MIN_FITTED_HEIGHT);
    }
}
