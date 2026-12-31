// SPDX-License-Identifier: GPL-3.0-or-later
//! The single table of keybindings: what each chord means, in which scope,
//! and how to display it. Dispatch (`src/app/update/keyboard.rs`), tooltips,
//! menu hints, the Help dialog, and the README shortcut table all read this
//! table instead of carrying their own copy.

/// Something a chord can trigger. The app layer maps each variant onto a
/// `Message` or a direct `State` method; this module only decides which
/// `Command`, if any, a chord means in a given scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    OpenFile,
    OpenFolder,
    CloseCurrent,
    /// Export the current document to PDF and hand it to the OS (TASK-023).
    Print,
    Quit,
    FindInDocument,
    FindNext,
    FindPrevious,
    FocusFolderSearch,
    ToggleFiles,
    ToggleRightGutter,
    ToggleMinimap,
    ToggleFrontmatter,
    ToggleReadingLayout,
    ToggleFullscreen,
    ToggleSourceView,
    ShowOutline,
    ShowDetails,
    CycleRightTab,
    CycleLeftTab,
    /// Opens a folder picker whose result becomes a new tab (STORY-018.05) -- the keyboard/menu
    /// counterpart of the folder tab strip's own add button (`Message::OpenFolderInNewTabClicked`).
    OpenFolderInNewTab,
    /// Ctrl/⌘+Tab: switch to the next folder tab, wrapping around (doc-008's Keyboard section).
    /// Distinct from `CycleRightTab`/`CycleLeftTab`, which cycle a gutter's own panel tabs
    /// (Outline/Details, Files/Recent, STORY-058) -- a different concept from the folder tabs
    /// this switches between.
    NextFolderTab,
    /// Ctrl/⌘+Shift+Tab: switch to the previous folder tab, wrapping around.
    PreviousFolderTab,
    /// Move focus to the next / previous control inside the open dialog.
    DialogFocusNext,
    DialogFocusPrevious,
    /// Activate the open dialog's safe default button (`iced` buttons
    /// aren't focusable, so Tab can't reach them; this stands in for
    /// clicking whichever button plain Enter would hit in a native dialog).
    DialogDefaultAction,
    /// Arrows: move between a button dialog's buttons; nothing in any other dialog.
    DialogArrowPrevious,
    DialogArrowNext,
    DialogUp,
    DialogDown,
    DialogPageUp,
    DialogPageDown,
    NavUp,
    NavDown,
    NavExpand,
    NavCollapse,
    NavToggleFolder,
    /// Shift+Tab in normal mode: focus the previous heading, image, or link in the document
    /// (issues #116, #118). Plain Tab shares `NavToggleFolder`'s chord — it tries the nav fold
    /// first and falls back to focusing the next one when that's a no-op.
    FocusPreviousTarget,
    ShowShortcuts,
    ReloadTheme,
    /// Rename the file or folder highlighted in the nav.
    RenameItem,
    /// Move the file or folder highlighted in the nav to the Trash.
    DeleteItem,
    /// Ctrl/⌘+N: create a new Markdown file in the open folder, the toolbar's New button's own
    /// action (STORY-082.06). No-op in Welcome mode, where there's no folder to create it in.
    NewMarkdownFile,
    /// Close the topmost menu or dialog.
    Dismiss,
    /// Close the Find bar.
    CloseFind,
    /// Clear the folder search while it holds text. (Escape then leaves the field, which the
    /// field does itself, so this binds only the first press.)
    ClearSearch,
    Copy,
    SelectAll,
    FindSelection,
    HistoryBack,
    HistoryForward,
    ScrollPageUp,
    ScrollPageDown,
    /// Scroll the preview up one line, without moving the nav cursor.
    ScrollLineUp,
    /// Scroll the preview down one line, without moving the nav cursor.
    ScrollLineDown,
    /// Grow the preview/source text one step (issue #76).
    ZoomIn,
    /// Shrink the preview/source text one step.
    ZoomOut,
    /// Return the preview/source text to its default size.
    ZoomReset,
    /// E: show the source editor instead of the preview.
    StartEdit,
    /// Esc, while editing: back to the preview, keeping the buffer.
    ExitEdit,
    /// Save the editing buffer to disk.
    SaveEdit,
    /// Undo the last edit.
    UndoEdit,
    /// Redo the last undone edit.
    RedoEdit,
    /// Keep Tab and Page keys in focused text fields instead of letting them fall through
    /// to View commands. Not shown in shortcut help.
    Noop,
}

/// The active input surfaces, innermost first. `State::input_scopes` builds
/// the stack; `resolve` walks it looking for the first scope that binds the
/// chord pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every mode: quit, open, gutter toggles, help.
    Global,
    /// Reading mode: nav arrows, Tab to fold folders, selection shortcuts.
    View,
    /// The Find bar is open.
    Find,
    /// The folder search input is focused (`State::search_focused`).
    Search,
    /// An in-window menu, the native menu, or the right-click context menu is open.
    Menu,
    /// The About or Shortcuts dialog is open.
    Dialog,
    /// The source editor is open (issue #84): Save/Undo/Redo bind here.
    Edit,
}

/// Display/Help-dialog sectioning, independent of dispatch `Scope`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    App,
    Files,
    Panels,
    Find,
    Navigation,
    Edit,
}

impl Group {
    pub fn label(self) -> &'static str {
        match self {
            Self::App => "App",
            Self::Files => "Files",
            Self::Panels => "Panels",
            Self::Find => "Find",
            Self::Navigation => "Navigation",
            Self::Edit => "Edit",
        }
    }
}

/// A key with no modifiers attached yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyName {
    Char(char),
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Tab,
    Escape,
    Enter,
    PageUp,
    PageDown,
    F2,
    F11,
    Insert,
    Delete,
    Backspace,
}

/// A chord: a key plus the modifiers held with it. `primary` is Ctrl on
/// Linux/Windows and ⌘ on macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub key: KeyName,
    pub primary: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Chord {
    const fn new(key: KeyName) -> Self {
        Self {
            key,
            primary: false,
            shift: false,
            alt: false,
        }
    }

    const fn primary(key: KeyName) -> Self {
        Self::new(key).with_primary()
    }

    const fn with_primary(mut self) -> Self {
        self.primary = true;
        self
    }

    const fn with_shift(mut self) -> Self {
        self.shift = true;
        self
    }

    const fn with_alt(mut self) -> Self {
        self.alt = true;
        self
    }

    /// Renders the chord for display, e.g. `⌘⇧O` on macOS, `Ctrl+Shift+O`
    /// elsewhere.
    pub fn display(self, mac: bool) -> String {
        let mut out = String::new();
        if mac {
            if self.primary {
                out.push('⌘');
            }
            if self.shift {
                out.push('⇧');
            }
            if self.alt {
                out.push('⌥');
            }
            out.push_str(&self.key_label(mac));
        } else {
            let mut parts = Vec::new();
            if self.primary {
                parts.push("Ctrl".to_string());
            }
            if self.shift {
                parts.push("Shift".to_string());
            }
            if self.alt {
                parts.push("Alt".to_string());
            }
            parts.push(self.key_label(mac));
            out.push_str(&parts.join("+"));
        }
        out
    }

    /// Platform-agnostic chord text for prose read by both audiences at
    /// once, e.g. `Ctrl/⌘ Shift O` — the README's existing style. Only the
    /// README drift test below reads this; the UI shows `display` instead.
    #[cfg(test)]
    pub fn display_combined(self) -> String {
        let mut parts = Vec::new();
        if self.primary {
            parts.push("Ctrl/⌘".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        parts.push(self.key_label(false));
        parts.join(" ")
    }

    fn key_label(self, mac: bool) -> String {
        match self.key {
            KeyName::Char(c) => c.to_ascii_uppercase().to_string(),
            KeyName::ArrowUp => "↑".to_string(),
            KeyName::ArrowDown => "↓".to_string(),
            KeyName::ArrowLeft => "←".to_string(),
            KeyName::ArrowRight => "→".to_string(),
            KeyName::Tab => "Tab".to_string(),
            KeyName::Escape => "Escape".to_string(),
            KeyName::Enter => {
                if mac {
                    "↩".to_string()
                } else {
                    "Enter".to_string()
                }
            }
            KeyName::PageUp => "Page Up".to_string(),
            KeyName::PageDown => "Page Down".to_string(),
            KeyName::F2 => "F2".to_string(),
            KeyName::F11 => "F11".to_string(),
            KeyName::Insert => "Insert".to_string(),
            KeyName::Delete => "Delete".to_string(),
            KeyName::Backspace => {
                if mac {
                    "⌫".to_string()
                } else {
                    "Backspace".to_string()
                }
            }
        }
    }
}

/// One entry of the keymap table.
#[derive(Debug, Clone, Copy)]
pub struct Binding {
    pub command: Command,
    pub chord: Chord,
    pub scope: Scope,
    pub group: Group,
    pub label: &'static str,
}

const fn binding(
    command: Command,
    chord: Chord,
    scope: Scope,
    group: Group,
    label: &'static str,
) -> Binding {
    Binding {
        command,
        chord,
        scope,
        group,
        label,
    }
}

/// The keymap: every default binding, in no particular dispatch order.
// The table below reads far better with bare variant names than with 200 prefixes.
#[allow(clippy::enum_glob_use)]
pub fn defaults() -> &'static [Binding] {
    use Command::*;
    use KeyName::*;
    use Scope::*;

    const DEFAULTS: &[Binding] = &[
        binding(
            OpenFile,
            Chord::primary(Char('o')),
            Global,
            Group::Files,
            "Open file",
        ),
        binding(
            OpenFolder,
            Chord::primary(Char('o')).with_shift(),
            Global,
            Group::Files,
            "Open folder",
        ),
        binding(
            CloseCurrent,
            Chord::primary(Char('w')),
            Global,
            Group::Files,
            "Close current",
        ),
        binding(
            Print,
            Chord::primary(Char('p')),
            Global,
            Group::Files,
            "Print",
        ),
        binding(Quit, Chord::primary(Char('q')), Global, Group::App, "Quit"),
        // Quit still works from a dialog, which hides every other scope.
        binding(Quit, Chord::primary(Char('q')), Dialog, Group::App, "Quit"),
        binding(
            ToggleFiles,
            Chord::primary(Char('b')),
            Global,
            Group::Panels,
            "Toggle Files sidebar",
        ),
        binding(
            ToggleRightGutter,
            Chord::primary(Char('b')).with_alt(),
            Global,
            Group::Panels,
            "Toggle right gutter",
        ),
        binding(
            ToggleMinimap,
            Chord::primary(Char('m')).with_shift(),
            Global,
            Group::Panels,
            "Toggle minimap",
        ),
        binding(
            ToggleFrontmatter,
            Chord::primary(Char('y')).with_shift(),
            Global,
            Group::Panels,
            "Toggle frontmatter",
        ),
        binding(
            ToggleSourceView,
            Chord::primary(Char('s')).with_alt(),
            Global,
            Group::Panels,
            "View source",
        ),
        binding(
            ShowOutline,
            Chord::primary(Char('1')).with_alt(),
            Global,
            Group::Panels,
            "Show Outline",
        ),
        binding(
            ShowDetails,
            Chord::primary(Char('2')).with_alt(),
            Global,
            Group::Panels,
            "Show Details",
        ),
        binding(
            CycleRightTab,
            Chord::new(PageUp),
            View,
            Group::Panels,
            "Cycle right tab",
        ),
        binding(
            CycleRightTab,
            Chord::new(PageDown),
            View,
            Group::Panels,
            "Cycle right tab",
        ),
        binding(
            CycleLeftTab,
            Chord::new(PageUp).with_primary().with_shift(),
            Global,
            Group::Panels,
            "Cycle left tab",
        ),
        binding(
            CycleLeftTab,
            Chord::new(PageDown).with_primary().with_shift(),
            Global,
            Group::Panels,
            "Cycle left tab",
        ),
        binding(
            OpenFolderInNewTab,
            Chord::primary(Char('n')).with_shift(),
            Global,
            Group::Files,
            "Open folder in new tab",
        ),
        binding(
            NextFolderTab,
            Chord::primary(Tab),
            Global,
            Group::Files,
            "Next folder tab",
        ),
        binding(
            PreviousFolderTab,
            Chord::primary(Tab).with_shift(),
            Global,
            Group::Files,
            "Previous folder tab",
        ),
        binding(
            ShowShortcuts,
            Chord::primary(Char('/')),
            Global,
            Group::App,
            "Show shortcuts",
        ),
        binding(
            ReloadTheme,
            Chord::primary(Char('r')).with_shift(),
            Global,
            Group::App,
            "Reload theme",
        ),
        binding(
            FindInDocument,
            Chord::primary(Char('f')),
            View,
            Group::Find,
            "Find in document",
        ),
        binding(
            FindNext,
            Chord::primary(Char('g')),
            View,
            Group::Find,
            "Next match",
        ),
        binding(
            FindPrevious,
            Chord::primary(Char('g')).with_shift(),
            View,
            Group::Find,
            "Previous match",
        ),
        binding(
            FindNext,
            Chord::primary(Char('g')),
            Find,
            Group::Find,
            "Next match",
        ),
        binding(
            FindPrevious,
            Chord::primary(Char('g')).with_shift(),
            Find,
            Group::Find,
            "Previous match",
        ),
        binding(FindNext, Chord::new(Enter), Find, Group::Find, "Next match"),
        binding(
            FindPrevious,
            Chord::new(Enter).with_shift(),
            Find,
            Group::Find,
            "Previous match",
        ),
        binding(
            CloseFind,
            Chord::new(Escape),
            Find,
            Group::Find,
            "Close Find",
        ),
        binding(
            ClearSearch,
            Chord::new(Escape),
            Search,
            Group::Files,
            "Clear search (again to leave it)",
        ),
        binding(
            Dismiss,
            Chord::new(Escape),
            Menu,
            Group::App,
            "Dismiss menu or dialog",
        ),
        binding(
            DialogFocusNext,
            Chord::new(Tab),
            Dialog,
            Group::App,
            "Next control in dialog",
        ),
        binding(
            DialogFocusPrevious,
            Chord::new(Tab).with_shift(),
            Dialog,
            Group::App,
            "Previous control in dialog",
        ),
        binding(
            Dismiss,
            Chord::new(Escape),
            Dialog,
            Group::App,
            "Dismiss menu or dialog",
        ),
        binding(
            DialogArrowPrevious,
            Chord::new(ArrowLeft),
            Dialog,
            Group::App,
            "Move between dialog controls",
        ),
        binding(
            DialogUp,
            Chord::new(ArrowUp),
            Dialog,
            Group::App,
            "Scroll dialog list, or move up",
        ),
        binding(
            DialogArrowNext,
            Chord::new(ArrowRight),
            Dialog,
            Group::App,
            "Move between dialog controls",
        ),
        binding(
            DialogDown,
            Chord::new(ArrowDown),
            Dialog,
            Group::App,
            "Scroll dialog list, or move down",
        ),
        binding(
            DialogPageUp,
            Chord::new(PageUp),
            Dialog,
            Group::App,
            "Scroll dialog list up a page",
        ),
        binding(
            DialogPageDown,
            Chord::new(PageDown),
            Dialog,
            Group::App,
            "Scroll dialog list down a page",
        ),
        binding(
            DialogDefaultAction,
            Chord::new(Enter),
            Dialog,
            Group::App,
            "Activate dialog's default button",
        ),
        binding(
            Dismiss,
            Chord::new(Escape),
            Global,
            Group::App,
            "Dismiss menu or dialog",
        ),
        // Ctrl/⌘ P moved to Print (TASK-023); this keeps the Ctrl/⌘ Shift F alias it already
        // had (issue #122) as its only chord.
        binding(
            FocusFolderSearch,
            Chord::primary(Char('f')).with_shift(),
            Global,
            Group::Files,
            "Focus folder search",
        ),
        binding(
            RenameItem,
            Chord::new(F2),
            View,
            Group::Files,
            "Rename selected file or folder",
        ),
        binding(
            DeleteItem,
            Chord::new(Delete),
            View,
            Group::Files,
            "Move selected file or folder to Trash",
        ),
        binding(
            DeleteItem,
            Chord::primary(Backspace),
            View,
            Group::Files,
            "Move selected file or folder to Trash",
        ),
        // Global, not View: available whenever a folder is open, independent of nav focus or
        // selection, the same as the toolbar's own New button (STORY-082.06).
        binding(
            NewMarkdownFile,
            Chord::primary(Char('n')),
            Global,
            Group::Files,
            "New Markdown file",
        ),
        binding(
            NavDown,
            Chord::new(ArrowDown),
            View,
            Group::Navigation,
            "Move through Files or Recent",
        ),
        binding(
            NavUp,
            Chord::new(ArrowUp),
            View,
            Group::Navigation,
            "Move through Files or Recent",
        ),
        binding(
            NavExpand,
            Chord::new(ArrowRight),
            View,
            Group::Navigation,
            "Expand",
        ),
        binding(
            NavCollapse,
            Chord::new(ArrowLeft),
            View,
            Group::Navigation,
            "Collapse",
        ),
        binding(
            NavToggleFolder,
            Chord::new(Tab),
            View,
            Group::Navigation,
            "Toggle folder, or focus the next heading/image/link",
        ),
        binding(
            FocusPreviousTarget,
            Chord::new(Tab).with_shift(),
            View,
            Group::Navigation,
            "Focus the previous heading/image/link",
        ),
        binding(
            Copy,
            Chord::primary(Char('c')),
            View,
            Group::Navigation,
            "Copy selected text",
        ),
        // The legacy X11/Windows copy chord (issue predates this table): always the literal
        // Ctrl key, bound the same as Ctrl+C so menu/dialog/search containment comes from
        // `Scope` instead of a hand-rolled guard at the call site.
        binding(
            Copy,
            Chord::primary(Insert),
            View,
            Group::Navigation,
            "Copy selected text",
        ),
        binding(
            SelectAll,
            Chord::primary(Char('a')),
            View,
            Group::Navigation,
            "Select all preview text",
        ),
        binding(
            FindSelection,
            Chord::primary(Char('e')),
            View,
            Group::Navigation,
            "Find the selected text",
        ),
        binding(
            HistoryBack,
            Chord::new(ArrowLeft).with_alt(),
            View,
            Group::Navigation,
            "Back",
        ),
        binding(
            HistoryForward,
            Chord::new(ArrowRight).with_alt(),
            View,
            Group::Navigation,
            "Forward",
        ),
        binding(
            HistoryBack,
            Chord::primary(Char('[')),
            View,
            Group::Navigation,
            "Back",
        ),
        binding(
            HistoryForward,
            Chord::primary(Char(']')),
            View,
            Group::Navigation,
            "Forward",
        ),
        binding(
            ScrollPageUp,
            Chord::primary(PageUp),
            View,
            Group::Navigation,
            "Scroll up a page",
        ),
        binding(
            ScrollPageDown,
            Chord::primary(PageDown),
            View,
            Group::Navigation,
            "Scroll down a page",
        ),
        binding(
            ScrollLineUp,
            Chord::primary(ArrowUp),
            View,
            Group::Navigation,
            "Scroll up a line",
        ),
        binding(
            ScrollLineDown,
            Chord::primary(ArrowDown),
            View,
            Group::Navigation,
            "Scroll down a line",
        ),
        binding(
            ZoomIn,
            Chord::primary(Char('=')),
            Global,
            Group::Panels,
            "Zoom in",
        ),
        binding(
            ZoomIn,
            Chord::primary(Char('+')).with_shift(),
            Global,
            Group::Panels,
            "Zoom in",
        ),
        binding(
            ZoomOut,
            Chord::primary(Char('-')),
            Global,
            Group::Panels,
            "Zoom out",
        ),
        binding(
            ZoomReset,
            Chord::primary(Char('0')),
            Global,
            Group::Panels,
            "Reset zoom",
        ),
        binding(
            StartEdit,
            Chord::new(Char('e')),
            View,
            Group::Edit,
            "Edit document",
        ),
        binding(
            ToggleReadingLayout,
            Chord::new(Enter),
            View,
            Group::Panels,
            "Hide or restore panels",
        ),
        binding(
            ToggleFullscreen,
            Chord::new(F11),
            Global,
            Group::Panels,
            "Full screen",
        ),
        binding(
            ExitEdit,
            Chord::new(Escape),
            Edit,
            Group::Edit,
            "Stop editing",
        ),
        binding(
            SaveEdit,
            Chord::primary(Char('s')),
            Edit,
            Group::Edit,
            "Save",
        ),
        // Ctrl/⌘+S also saves straight from the "Save changes?" prompt (STORY-082.01), the
        // same reflex that already works everywhere else — Dialog hides every other scope, so
        // this is the only way the chord reaches a save while that dialog is up.
        binding(
            SaveEdit,
            Chord::primary(Char('s')),
            Dialog,
            Group::Edit,
            "Save",
        ),
        binding(
            UndoEdit,
            Chord::primary(Char('z')),
            Edit,
            Group::Edit,
            "Undo",
        ),
        binding(
            RedoEdit,
            Chord::primary(Char('z')).with_shift(),
            Edit,
            Group::Edit,
            "Redo",
        ),
        // Ctrl+Y is the platform-native redo on Windows/Linux (Office, Notepad, most Win32
        // apps) — VS Code, Chrome and Sublime bind both chords for the same reason (STORY-082.03).
        // Not registered on macOS, where Ctrl/⌘+Y has no established meaning for this app.
        #[cfg(not(target_os = "macos"))]
        binding(
            RedoEdit,
            Chord::primary(Char('y')),
            Edit,
            Group::Edit,
            "Redo",
        ),
        // Tab/Shift+Tab must not fall through from Search, Find, or Edit to View's focus
        // cycling (issue #116) — see `Command::Noop`.
        binding(Noop, Chord::new(Tab), Search, Group::Files, ""),
        binding(Noop, Chord::new(Tab).with_shift(), Search, Group::Files, ""),
        binding(Noop, Chord::new(Tab), Find, Group::Find, ""),
        binding(Noop, Chord::new(Tab).with_shift(), Find, Group::Find, ""),
        binding(Noop, Chord::new(Tab), Edit, Group::Edit, ""),
        binding(Noop, Chord::new(Tab).with_shift(), Edit, Group::Edit, ""),
        binding(Noop, Chord::new(Enter), Edit, Group::Edit, ""),
        // Text inputs own page movement even when an uncaptured key reaches the app.
        binding(Noop, Chord::new(PageUp), Search, Group::Files, ""),
        binding(Noop, Chord::new(PageDown), Search, Group::Files, ""),
        binding(Noop, Chord::primary(PageUp), Search, Group::Files, ""),
        binding(Noop, Chord::primary(PageDown), Search, Group::Files, ""),
        binding(Noop, Chord::new(PageUp), Find, Group::Find, ""),
        binding(Noop, Chord::new(PageDown), Find, Group::Find, ""),
        binding(Noop, Chord::primary(PageUp), Find, Group::Find, ""),
        binding(Noop, Chord::primary(PageDown), Find, Group::Find, ""),
        binding(Noop, Chord::new(PageUp), Edit, Group::Edit, ""),
        binding(Noop, Chord::new(PageDown), Edit, Group::Edit, ""),
        binding(Noop, Chord::primary(PageUp), Edit, Group::Edit, ""),
        binding(Noop, Chord::primary(PageDown), Edit, Group::Edit, ""),
        // Ctrl+Tab/Ctrl+Shift+Tab must not reach `Global`'s folder-tab cycling behind an open
        // dialog or menu (STORY-018.05 AC#3) -- `Dialog` already claims plain Tab this way
        // (`DialogFocusNext`/`DialogFocusPrevious` above); these chords get the same explicit
        // treatment rather than relying on `Global` being absent from the scope stack there.
        binding(Noop, Chord::primary(Tab), Dialog, Group::App, ""),
        binding(
            Noop,
            Chord::primary(Tab).with_shift(),
            Dialog,
            Group::App,
            "",
        ),
        binding(Noop, Chord::primary(Tab), Menu, Group::App, ""),
        binding(Noop, Chord::primary(Tab).with_shift(), Menu, Group::App, ""),
    ];
    DEFAULTS
}

/// The first scope in `scopes` (innermost first) that binds `chord` wins;
/// a narrower scope can shadow a wider one without removing it.
pub fn resolve(scopes: &[Scope], chord: Chord) -> Option<Command> {
    scopes.iter().find_map(|scope| {
        defaults()
            .iter()
            .find(|binding| binding.scope == *scope && binding.chord == chord)
            .map(|binding| binding.command)
    })
}

/// `command`'s first bound chord, if it has one.
pub fn chord_for(command: Command) -> Option<Chord> {
    defaults()
        .iter()
        .find(|binding| binding.command == command)
        .map(|binding| binding.chord)
}

/// The display chord for `command`'s first binding, if it has one — used by
/// tooltips and menu rows.
pub fn label_for(command: Command, mac: bool) -> Option<String> {
    chord_for(command).map(|chord| chord.display(mac))
}

/// Every binding, sectioned by `Group` in a fixed, stable order, one line
/// per distinct chord+label within a section. Shared by the Help dialog and
/// the README drift test so both read the same table.
pub fn help_sections(mac: bool) -> Vec<(&'static str, Vec<String>)> {
    const ORDER: [Group; 6] = [
        Group::App,
        Group::Files,
        Group::Panels,
        Group::Find,
        Group::Navigation,
        Group::Edit,
    ];
    ORDER
        .into_iter()
        .map(|group| {
            let mut lines: Vec<String> = defaults()
                .iter()
                .filter(|binding| {
                    binding.group == group && !matches!(binding.command, Command::Noop)
                })
                .map(|binding| format!("{}  {}", binding.chord.display(mac), binding.label))
                .collect();
            lines.dedup();
            (group.label(), lines)
        })
        .collect()
}

/// docs/man/USAGE.md's quick-reference rows, in display order — a curated
/// subset of `defaults()` (the Help dialog shows everything). The drift
/// test below checks these against the checked-in doc, so an edited
/// chord that isn't also updated there fails the build.
#[cfg(test)]
fn usage_doc_rows() -> Vec<(&'static str, String)> {
    let chord =
        |command| chord_for(command).expect("docs/man/USAGE.md command must have a binding");
    vec![
        ("Open file", chord(Command::OpenFile).display_combined()),
        ("Open folder", chord(Command::OpenFolder).display_combined()),
        (
            "Close current",
            chord(Command::CloseCurrent).display_combined(),
        ),
        ("Print", chord(Command::Print).display_combined()),
        (
            "Toggle Files sidebar",
            chord(Command::ToggleFiles).display_combined(),
        ),
        (
            "Toggle right gutter",
            chord(Command::ToggleRightGutter).display_combined(),
        ),
        (
            "Toggle minimap",
            chord(Command::ToggleMinimap).display_combined(),
        ),
        (
            "Toggle frontmatter",
            chord(Command::ToggleFrontmatter).display_combined(),
        ),
        (
            "View source",
            chord(Command::ToggleSourceView).display_combined(),
        ),
        (
            "Zoom in / out / reset",
            format!(
                "{} / {} / {}",
                chord(Command::ZoomIn).display_combined(),
                chord(Command::ZoomOut).display_combined(),
                chord(Command::ZoomReset).display_combined()
            ),
        ),
        (
            "Show Outline",
            chord(Command::ShowOutline).display_combined(),
        ),
        (
            "Show Details",
            chord(Command::ShowDetails).display_combined(),
        ),
        (
            "Cycle Outline / Details",
            format!(
                "{} / {}",
                chord(Command::CycleRightTab).display_combined(),
                Chord::new(KeyName::PageDown).display_combined()
            ),
        ),
        (
            "Cycle Files / Recent",
            format!(
                "{} / {}",
                chord(Command::CycleLeftTab).display_combined(),
                Chord::primary(KeyName::PageDown)
                    .with_shift()
                    .display_combined()
            ),
        ),
        (
            "Find in document",
            chord(Command::FindInDocument).display_combined(),
        ),
        (
            "Next / previous match",
            format!(
                "{} / {}",
                chord(Command::FindNext).display_combined(),
                chord(Command::FindPrevious).display_combined()
            ),
        ),
        (
            "Focus folder search",
            chord(Command::FocusFolderSearch).display_combined(),
        ),
        ("Move through visible files", "↑ / ↓".to_string()),
        (
            "Rename selected file or folder",
            chord(Command::RenameItem).display_combined(),
        ),
        (
            "Move selected file or folder to Trash",
            format!(
                "{} or {}",
                chord(Command::DeleteItem).display_combined(),
                Chord::primary(KeyName::Backspace).display_combined()
            ),
        ),
        (
            "New Markdown file",
            chord(Command::NewMarkdownFile).display_combined(),
        ),
        (
            "Scroll preview a page",
            format!(
                "{} / {}",
                chord(Command::ScrollPageUp).display_combined(),
                chord(Command::ScrollPageDown).display_combined()
            ),
        ),
        (
            "Scroll preview a line",
            format!(
                "{} / {}",
                chord(Command::ScrollLineUp).display_combined(),
                chord(Command::ScrollLineDown).display_combined()
            ),
        ),
        (
            "Select all preview text",
            chord(Command::SelectAll).display_combined(),
        ),
        (
            "Copy selected text",
            format!("{} or Ctrl Insert", chord(Command::Copy).display_combined()),
        ),
        (
            "Find the selected text",
            chord(Command::FindSelection).display_combined(),
        ),
        (
            "Edit document",
            chord(Command::StartEdit).display_combined(),
        ),
        (
            "Hide or restore panels",
            chord(Command::ToggleReadingLayout).display_combined(),
        ),
        (
            "Full screen",
            chord(Command::ToggleFullscreen).display_combined(),
        ),
        (
            "Save / Undo / Redo",
            format!(
                "{} / {} / {} (Windows/Linux: Ctrl Y also redoes)",
                chord(Command::SaveEdit).display_combined(),
                chord(Command::UndoEdit).display_combined(),
                chord(Command::RedoEdit).display_combined()
            ),
        ),
        (
            "Show keyboard shortcuts",
            chord(Command::ShowShortcuts).display_combined(),
        ),
        (
            "Reload theme",
            chord(Command::ReloadTheme).display_combined(),
        ),
        ("Quit", chord(Command::Quit).display_combined()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_chord_is_bound_twice_within_one_scope() {
        for scope in [
            Scope::Global,
            Scope::View,
            Scope::Find,
            Scope::Search,
            Scope::Menu,
            Scope::Dialog,
            Scope::Edit,
        ] {
            let mut seen = Vec::new();
            for binding in defaults().iter().filter(|b| b.scope == scope) {
                assert!(
                    !seen.contains(&binding.chord),
                    "{:?} is bound twice in {scope:?}",
                    binding.chord
                );
                seen.push(binding.chord);
            }
        }
    }

    #[test]
    fn a_narrower_scope_shadows_a_wider_one() {
        let escape = Chord::new(KeyName::Escape);
        assert_eq!(
            resolve(&[Scope::Find, Scope::View, Scope::Global], escape),
            Some(Command::CloseFind),
            "Find's Escape must win over Global's Dismiss"
        );
        assert_eq!(
            resolve(&[Scope::View, Scope::Global], escape),
            Some(Command::Dismiss),
            "with no Find scope active, Escape falls through to Global"
        );
    }

    #[test]
    fn escape_in_the_search_field_clears_it_before_anything_wider_acts() {
        let escape = Chord::new(KeyName::Escape);
        assert_eq!(
            resolve(&[Scope::Search, Scope::View, Scope::Global], escape),
            Some(Command::ClearSearch)
        );
        // A menu or dialog above the field still takes Escape first.
        assert_eq!(
            resolve(&[Scope::Menu, Scope::Search, Scope::Global], escape),
            Some(Command::Dismiss)
        );
    }

    #[test]
    fn enter_in_a_dialog_activates_its_default_action() {
        let scopes = [Scope::Dialog, Scope::View, Scope::Global];
        assert_eq!(
            resolve(&scopes, Chord::new(KeyName::Enter)),
            Some(Command::DialogDefaultAction)
        );
    }

    #[test]
    fn primary_p_prints_from_every_mode() {
        let chord = Chord::primary(KeyName::Char('p'));
        for scopes in [
            vec![Scope::Global],
            vec![Scope::View, Scope::Global],
            vec![Scope::Edit, Scope::View, Scope::Global],
        ] {
            assert_eq!(resolve(&scopes, chord), Some(Command::Print));
        }
        // The tooltip and README chord is the first binding.
        assert_eq!(chord_for(Command::Print), Some(chord));
    }

    #[test]
    fn primary_shift_f_focuses_folder_search_from_every_mode() {
        let chord = Chord::primary(KeyName::Char('f')).with_shift();
        for scopes in [
            vec![Scope::Global],
            vec![Scope::View, Scope::Global],
            vec![Scope::Edit, Scope::View, Scope::Global],
        ] {
            assert_eq!(resolve(&scopes, chord), Some(Command::FocusFolderSearch));
        }
        assert_eq!(chord_for(Command::FocusFolderSearch), Some(chord));
    }

    #[test]
    fn tab_in_a_dialog_moves_dialog_focus_instead_of_cycling_the_right_tab() {
        let scopes = [Scope::Dialog, Scope::View, Scope::Global];
        assert_eq!(
            resolve(&scopes, Chord::new(KeyName::Tab)),
            Some(Command::DialogFocusNext)
        );
        assert_eq!(
            resolve(&scopes, Chord::new(KeyName::Tab).with_shift()),
            Some(Command::DialogFocusPrevious)
        );
    }

    #[test]
    fn page_keys_cycle_right_tabs_unmodified_and_scroll_with_primary() {
        let scopes = [Scope::View, Scope::Global];
        for (key, scroll) in [
            (KeyName::PageUp, Command::ScrollPageUp),
            (KeyName::PageDown, Command::ScrollPageDown),
        ] {
            assert_eq!(
                resolve(&scopes, Chord::new(key)),
                Some(Command::CycleRightTab)
            );
            assert_eq!(resolve(&scopes, Chord::primary(key)), Some(scroll));
            assert_eq!(
                resolve(&scopes, Chord::primary(key).with_shift()),
                Some(Command::CycleLeftTab)
            );
        }
    }

    #[test]
    fn page_keys_belong_to_focused_text_inputs() {
        for scope in [Scope::Search, Scope::Find, Scope::Edit] {
            let scopes = [scope, Scope::View, Scope::Global];
            for key in [KeyName::PageUp, KeyName::PageDown] {
                for chord in [Chord::new(key), Chord::primary(key)] {
                    assert_eq!(
                        resolve(&scopes, chord),
                        Some(Command::Noop),
                        "{scope:?} {chord:?}"
                    );
                }
            }
        }
        assert_eq!(
            resolve(&[Scope::Dialog], Chord::new(KeyName::PageUp)),
            Some(Command::DialogPageUp)
        );
    }

    #[test]
    fn ctrl_insert_aliases_copy_and_is_contained_like_any_other_view_binding() {
        let ctrl_insert = Chord::primary(KeyName::Insert);
        assert_eq!(
            resolve(&[Scope::View, Scope::Global], ctrl_insert),
            Some(Command::Copy),
            "Ctrl+Insert must resolve the same as Ctrl+C"
        );
        // Ctrl+C is still the first (and thus displayed/tooltip) binding for Copy.
        assert_eq!(
            chord_for(Command::Copy),
            Some(Chord::primary(KeyName::Char('c')))
        );
        // A table-driven binding is contained by scope like any other: no special-cased
        // `menu_open()` guard needed at the call site.
        assert_eq!(resolve(&[Scope::Menu, Scope::Global], ctrl_insert), None);
        assert_eq!(resolve(&[Scope::Dialog], ctrl_insert), None);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn ctrl_y_aliases_redo_on_windows_and_linux() {
        let ctrl_y = Chord::primary(KeyName::Char('y'));
        assert_eq!(resolve(&[Scope::Edit], ctrl_y), Some(Command::RedoEdit));
        // Ctrl+Shift+Z is still the first (and thus displayed/tooltip) binding for Redo.
        assert_eq!(
            chord_for(Command::RedoEdit),
            Some(Chord::primary(KeyName::Char('z')).with_shift())
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ctrl_y_has_no_meaning_on_macos() {
        let ctrl_y = Chord::primary(KeyName::Char('y'));
        assert_eq!(resolve(&[Scope::Edit], ctrl_y), None);
    }

    #[test]
    fn zoom_chords_resolve_globally() {
        let scopes = [Scope::View, Scope::Global];
        assert_eq!(
            resolve(&scopes, Chord::primary(KeyName::Char('='))),
            Some(Command::ZoomIn)
        );
        assert_eq!(
            resolve(&scopes, Chord::primary(KeyName::Char('+')).with_shift()),
            Some(Command::ZoomIn)
        );
        assert_eq!(
            resolve(&scopes, Chord::primary(KeyName::Char('-'))),
            Some(Command::ZoomOut)
        );
        assert_eq!(
            resolve(&scopes, Chord::primary(KeyName::Char('0'))),
            Some(Command::ZoomReset)
        );
    }

    #[test]
    fn an_unbound_chord_resolves_to_nothing() {
        let chord = Chord::primary(KeyName::Char('z'));
        assert_eq!(resolve(&[Scope::Global, Scope::View], chord), None);
    }

    #[test]
    fn display_formats_the_primary_modifier_per_platform() {
        let chord = Chord::primary(KeyName::Char('o')).with_shift();
        assert_eq!(chord.display(true), "⌘⇧O");
        assert_eq!(chord.display(false), "Ctrl+Shift+O");
    }

    #[test]
    fn label_for_finds_a_commands_chord() {
        assert_eq!(
            label_for(Command::OpenFile, false).as_deref(),
            Some("Ctrl+O")
        );
        assert_eq!(label_for(Command::OpenFolder, true).as_deref(), Some("⌘⇧O"));
    }

    /// Tab/Shift+Tab must never fall through from Search, Find, or Edit to `View`'s focus
    /// cycling (issue #116): each of those scopes claims the chord itself.
    #[test]
    fn tab_does_not_fall_through_to_view_focus_cycling_from_search_find_or_edit() {
        let tab = Chord::new(KeyName::Tab);
        let shift_tab = Chord::new(KeyName::Tab).with_shift();
        for scope in [Scope::Search, Scope::Find, Scope::Edit] {
            let scopes = [scope, Scope::View, Scope::Global];
            assert_eq!(
                resolve(&scopes, tab),
                Some(Command::Noop),
                "{scope:?} must consume Tab instead of letting it reach View"
            );
            assert_eq!(
                resolve(&scopes, shift_tab),
                Some(Command::Noop),
                "{scope:?} must consume Shift+Tab instead of letting it reach View"
            );
        }
    }

    /// Ctrl/⌘+Tab and Ctrl/⌘+Shift+Tab resolve to the folder-tab commands from every normal
    /// scope stack, including from Search, Find, and Edit (STORY-018.05 AC#1) -- unlike plain
    /// Tab, none of those scopes bind the primary-modified chord, so it falls through to
    /// `Global` undisturbed.
    #[test]
    fn ctrl_tab_resolves_to_folder_tab_cycling_from_every_normal_scope() {
        let next = Chord::primary(KeyName::Tab);
        let previous = Chord::primary(KeyName::Tab).with_shift();
        for scope in [Scope::Search, Scope::Find, Scope::Edit, Scope::View] {
            let scopes = [scope, Scope::View, Scope::Global];
            assert_eq!(
                resolve(&scopes, next),
                Some(Command::NextFolderTab),
                "{scope:?} must let Ctrl+Tab reach Global's folder-tab cycling"
            );
            assert_eq!(
                resolve(&scopes, previous),
                Some(Command::PreviousFolderTab),
                "{scope:?} must let Ctrl+Shift+Tab reach Global's folder-tab cycling"
            );
        }
    }

    /// AC#3: Ctrl+Tab/Ctrl+Shift+Tab do nothing behind an open dialog or menu -- `Dialog` and
    /// `Menu` claim the chord themselves rather than relying on `Global` being absent from the
    /// scope stack there (the same defensive treatment `Dialog` already gives plain Tab).
    #[test]
    fn ctrl_tab_is_claimed_by_dialog_and_menu_instead_of_cycling_folder_tabs() {
        let next = Chord::primary(KeyName::Tab);
        let previous = Chord::primary(KeyName::Tab).with_shift();
        for chord in [next, previous] {
            assert_eq!(resolve(&[Scope::Dialog], chord), Some(Command::Noop));
            assert_eq!(
                resolve(&[Scope::Menu, Scope::Global], chord),
                Some(Command::Noop),
                "Menu must consume the chord instead of letting it reach Global"
            );
        }
    }

    /// AC#2: the new menu command's shortcut doesn't collide with any other binding.
    #[test]
    fn open_folder_in_new_tab_has_its_own_non_colliding_chord() {
        let chord = chord_for(Command::OpenFolderInNewTab).expect("must have a binding");
        let colliding = defaults().iter().find(|binding| {
            binding.chord == chord
                && binding.scope == Scope::Global
                && binding.command != Command::OpenFolderInNewTab
        });
        assert_eq!(colliding.map(|binding| binding.command), None);
    }

    #[test]
    fn ctrl_n_resolves_to_new_markdown_file_and_has_no_colliding_chord() {
        let scopes = [Scope::View, Scope::Global];
        assert_eq!(
            resolve(&scopes, Chord::primary(KeyName::Char('n'))),
            Some(Command::NewMarkdownFile)
        );
        let chord = chord_for(Command::NewMarkdownFile).expect("must have a binding");
        let colliding = defaults().iter().find(|binding| {
            binding.chord == chord
                && (binding.scope == Scope::Global
                    || binding.scope == Scope::View
                    || binding.scope == Scope::Edit)
                && binding.command != Command::NewMarkdownFile
        });
        assert_eq!(colliding.map(|binding| binding.command), None);
    }

    /// AC#5: the Shortcuts (Help) dialog walks `help_sections` verbatim, so a real label there
    /// is all it takes for a command to show up in it -- this just confirms the label made it
    /// into the table, under the group the other folder-tab-adjacent commands live in.
    #[test]
    fn help_sections_lists_the_new_folder_tab_commands() {
        let sections = help_sections(false);
        let files = &sections
            .iter()
            .find(|(group, _)| *group == "Files")
            .expect("a Files section exists")
            .1;
        for label in [
            "Open folder in new tab",
            "Next folder tab",
            "Previous folder tab",
        ] {
            assert!(
                files.iter().any(|line| line.contains(label)),
                "Files section must list {label:?}: {files:?}"
            );
        }
    }

    /// Catches a chord changed in `defaults()` without updating
    /// docs/man/USAGE.md's shortcut table (or vice versa). Only cell content
    /// is compared, not column padding.
    #[test]
    fn usage_doc_shortcut_table_matches_the_keymap() {
        let usage_doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/man/USAGE.md"));
        let table_start = usage_doc
            .find("| Action")
            .expect("docs/man/USAGE.md must have a shortcut table");
        let mut lines = usage_doc[table_start..].lines().skip(2);
        for (action, shortcut) in usage_doc_rows() {
            let line = lines.next().unwrap_or_else(|| {
                panic!("docs/man/USAGE.md table is missing a row for {action:?}")
            });
            let mut cells = line.trim_matches('|').split('|').map(str::trim);
            assert_eq!(
                cells.next(),
                Some(action),
                "docs/man/USAGE.md's action text drifted from the keymap"
            );
            assert_eq!(
                cells.next(),
                Some(shortcut.as_str()),
                "docs/man/USAGE.md's shortcut drifted from the keymap for {action:?}"
            );
        }
    }
}
