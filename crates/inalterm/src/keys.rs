//! The app's actions and their default keys (Windows Terminal and VS Code habits). They live in the "Workspace" key
//! context (the main window's root), so a focused terminal still gets every key that is not bound here. Ctrl+W is the
//! shell's (delete a word) while a terminal has the keyboard, and closes a page tab elsewhere.

use gpui_kit::{App, KeyBinding, NoAction};

gpui_kit::actions!(
    inalterm,
    [
        NewTab,
        NewWindow,
        ClosePane,
        CloseSplit,
        SplitRight,
        SplitDown,
        SplitLeft,
        SplitUp,
        FocusLeft,
        FocusRight,
        FocusUp,
        FocusDown,
        NextTab,
        PrevTab,
        MoveTabLeft,
        MoveTabRight,
        ToggleZoom,
        Equalize,
        ToggleSidebar,
        FocusFileTree,
        OpenSettings,
        OpenExtensions,
        CommandPalette,
        SelectTheme,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        Quit,
        /// Gives the active tab a name of its own.
        RenameTab,
        /// Opens a window whose shells run as administrator (Windows asks first).
        NewAdminWindow,
        /// Restarts inalterm; running programs keep running.
        Restart,
        /// Applies the downloaded update and restarts; running programs keep running.
        RestartToUpdate,
    ]
);

// The Mac's Hide and Hide Others (Command+H, Option+Command+H), which the app menu shows.
#[cfg(target_os = "macos")]
gpui_kit::actions!(inalterm_mac, [HideApp, HideOthers]);

pub const CONTEXT: &str = "Workspace";

/// The menu bar a Mac app is expected to have: the app menu (settings, hide, quit) and the menus that show the
/// shortcuts. Without it Command+Q and Command+H do nothing outside the window's own bindings.
#[cfg(target_os = "macos")]
pub fn set_menus(cx: &mut App) {
    use gpui_kit::{Menu, MenuItem, SystemMenuType};
    cx.bind_keys([KeyBinding::new("cmd-h", HideApp, None), KeyBinding::new("cmd-alt-h", HideOthers, None)]);
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.set_menus(vec![
        Menu::new("inalterm").items([
            MenuItem::action("Settings...", OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Hide inalterm", HideApp),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::separator(),
            MenuItem::action("Quit inalterm", Quit),
        ]),
        Menu::new("Shell").items([
            MenuItem::action("New Tab", NewTab),
            MenuItem::action("New Window", NewWindow),
            MenuItem::separator(),
            MenuItem::action("Split Right", SplitRight),
            MenuItem::action("Split Down", SplitDown),
            MenuItem::separator(),
            MenuItem::action("Close", ClosePane),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Copy", inal_term::actions::Copy),
            MenuItem::action("Paste", inal_term::actions::Paste),
            MenuItem::action("Select All", inal_term::actions::SelectAll),
            MenuItem::separator(),
            MenuItem::action("Find", inal_term::actions::Find),
            MenuItem::action("Clear", inal_term::actions::Clear),
        ]),
        Menu::new("View").items([
            MenuItem::action("Toggle File Tree", ToggleSidebar),
            MenuItem::action("Zoom Pane", ToggleZoom),
            MenuItem::separator(),
            MenuItem::action("Bigger", ZoomIn),
            MenuItem::action("Smaller", ZoomOut),
            MenuItem::action("Actual Size", ZoomReset),
            MenuItem::separator(),
            MenuItem::action("Command Palette", CommandPalette),
        ]),
        Menu::new("Window").items([MenuItem::action("Next Tab", NextTab), MenuItem::action("Previous Tab", PrevTab)]),
    ]);
}

/// The Mac's habits: the Command key does what Ctrl+Shift does elsewhere (Ctrl stays the program's, as in every Mac
/// terminal). Option is left to type characters, so the split and focus keys avoid it where they can.
#[cfg(target_os = "macos")]
pub fn bind_keys(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("cmd-t", NewTab, c),
        KeyBinding::new("cmd-n", NewWindow, c),
        KeyBinding::new("cmd-w", ClosePane, c),
        KeyBinding::new("cmd-d", SplitRight, c),
        KeyBinding::new("cmd-shift-d", SplitDown, c),
        KeyBinding::new("alt-left", FocusLeft, c),
        KeyBinding::new("alt-right", FocusRight, c),
        KeyBinding::new("alt-up", FocusUp, c),
        KeyBinding::new("alt-down", FocusDown, c),
        KeyBinding::new("cmd-alt-left", FocusLeft, c),
        KeyBinding::new("cmd-alt-right", FocusRight, c),
        KeyBinding::new("cmd-alt-up", FocusUp, c),
        KeyBinding::new("cmd-alt-down", FocusDown, c),
        KeyBinding::new("ctrl-tab", NextTab, c),
        KeyBinding::new("ctrl-shift-tab", PrevTab, c),
        KeyBinding::new("cmd-shift-]", NextTab, c),
        KeyBinding::new("cmd-}", NextTab, c),
        KeyBinding::new("cmd-shift-[", PrevTab, c),
        KeyBinding::new("cmd-{", PrevTab, c),
        KeyBinding::new("ctrl-shift-pagedown", MoveTabRight, c),
        KeyBinding::new("ctrl-shift-pageup", MoveTabLeft, c),
        KeyBinding::new("cmd-shift-enter", ToggleZoom, c),
        KeyBinding::new("cmd-b", ToggleSidebar, c),
        KeyBinding::new("cmd-shift-e", FocusFileTree, c),
        KeyBinding::new("cmd-,", OpenSettings, c),
        KeyBinding::new("cmd-shift-x", OpenExtensions, c),
        KeyBinding::new("cmd-shift-p", CommandPalette, c),
        KeyBinding::new("f1", CommandPalette, c),
        KeyBinding::new("cmd-=", ZoomIn, c),
        KeyBinding::new("cmd-+", ZoomIn, c),
        KeyBinding::new("cmd-shift-=", ZoomIn, c),
        KeyBinding::new("cmd--", ZoomOut, c),
        KeyBinding::new("cmd-0", ZoomReset, c),
        KeyBinding::new("cmd-q", Quit, c),
    ]);
    // the terminal's own Command keys (the other chords of the terminal still work as they do everywhere)
    let t = Some(inal_term::KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("cmd-c", inal_term::actions::Copy, t),
        KeyBinding::new("cmd-v", inal_term::actions::Paste, t),
        KeyBinding::new("cmd-k", inal_term::actions::Clear, t),
        KeyBinding::new("cmd-f", inal_term::actions::Find, t),
        KeyBinding::new("cmd-a", inal_term::actions::SelectAll, t),
        KeyBinding::new("cmd-up", inal_term::actions::ScrollToTop, t),
        KeyBinding::new("cmd-down", inal_term::actions::ScrollToBottom, t),
    ]);
    cx.bind_keys(["tab", "shift-tab", "ctrl-c", "f1"].map(|k| KeyBinding::new(k, NoAction, t)));
}

#[cfg(not(target_os = "macos"))]
pub fn bind_keys(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-t", NewTab, c),
        KeyBinding::new("ctrl-shift-n", NewWindow, c),
        KeyBinding::new("ctrl-shift-w", ClosePane, c),
        KeyBinding::new("ctrl-w", ClosePane, c),
        // Windows Terminal: alt-shift-plus / alt-shift-minus; the shifted key differs per layout, so all spellings
        KeyBinding::new("alt-shift-=", SplitRight, c),
        KeyBinding::new("alt-shift-+", SplitRight, c),
        KeyBinding::new("alt-+", SplitRight, c),
        KeyBinding::new("alt-shift--", SplitDown, c),
        KeyBinding::new("alt-shift-_", SplitDown, c),
        KeyBinding::new("alt-_", SplitDown, c),
        KeyBinding::new("ctrl-shift-d", SplitRight, c),
        KeyBinding::new("alt-left", FocusLeft, c),
        KeyBinding::new("alt-right", FocusRight, c),
        KeyBinding::new("alt-up", FocusUp, c),
        KeyBinding::new("alt-down", FocusDown, c),
        KeyBinding::new("ctrl-tab", NextTab, c),
        KeyBinding::new("ctrl-shift-tab", PrevTab, c),
        KeyBinding::new("ctrl-pagedown", NextTab, c),
        KeyBinding::new("ctrl-pageup", PrevTab, c),
        KeyBinding::new("ctrl-shift-pagedown", MoveTabRight, c),
        KeyBinding::new("ctrl-shift-pageup", MoveTabLeft, c),
        KeyBinding::new("ctrl-shift-enter", ToggleZoom, c),
        KeyBinding::new("ctrl-b", ToggleSidebar, c),
        KeyBinding::new("ctrl-shift-b", ToggleSidebar, c),
        KeyBinding::new("ctrl-shift-e", FocusFileTree, c),
        KeyBinding::new("ctrl-,", OpenSettings, c),
        KeyBinding::new("ctrl-shift-x", OpenExtensions, c),
        KeyBinding::new("ctrl-shift-p", CommandPalette, c),
        KeyBinding::new("f1", CommandPalette, c),
        KeyBinding::new("ctrl-=", ZoomIn, c),
        KeyBinding::new("ctrl-+", ZoomIn, c),
        KeyBinding::new("ctrl-shift-=", ZoomIn, c),
        KeyBinding::new("ctrl--", ZoomOut, c),
        KeyBinding::new("ctrl-0", ZoomReset, c),
    ]);
    // In a terminal these keys belong to the program (a shell, Claude Code): the window's bindings for them stand
    // down there. ctrl-w is the shell's (the exit pill still closes with it); tab and shift-tab complete and cycle
    // modes (gpui-kit's root moves the focus with them); ctrl-c interrupts (the root copies a UI selection with it);
    // ctrl-b backgrounds a command in Claude Code (ctrl-shift-b still toggles the file tree); f1 is a program's help.
    let t = Some(inal_term::KEY_CONTEXT);
    cx.bind_keys(["ctrl-w", "tab", "shift-tab", "ctrl-c", "ctrl-b", "f1"].map(|k| KeyBinding::new(k, NoAction, t)));
}

/// The key text for a binding as shown in tooltips and the palette (gpui's spelling, `widgets::kbd_hint` draws it).
pub mod hints {
    pub const NEW_TAB: &str = if cfg!(target_os = "macos") { "cmd-t" } else { "ctrl-shift-t" };
    pub const NEW_WINDOW: &str = if cfg!(target_os = "macos") { "cmd-n" } else { "ctrl-shift-n" };
    pub const CLOSE: &str = if cfg!(target_os = "macos") { "cmd-w" } else { "ctrl-shift-w" };
    pub const SPLIT_RIGHT: &str = if cfg!(target_os = "macos") { "cmd-d" } else { "alt-shift-=" };
    pub const SPLIT_DOWN: &str = if cfg!(target_os = "macos") { "cmd-shift-d" } else { "alt-shift--" };
    pub const FOCUS_LEFT: &str = "alt-left";
    pub const FOCUS_RIGHT: &str = "alt-right";
    pub const FOCUS_UP: &str = "alt-up";
    pub const FOCUS_DOWN: &str = "alt-down";
    pub const NEXT_TAB: &str = if cfg!(target_os = "macos") { "cmd-shift-]" } else { "ctrl-tab" };
    pub const PREV_TAB: &str = if cfg!(target_os = "macos") { "cmd-shift-[" } else { "ctrl-shift-tab" };
    pub const ZOOM: &str = if cfg!(target_os = "macos") { "cmd-shift-enter" } else { "ctrl-shift-enter" };
    pub const TOGGLE_SIDEBAR: &str = if cfg!(target_os = "macos") { "cmd-b" } else { "ctrl-shift-b" };
    pub const FILE_TREE: &str = if cfg!(target_os = "macos") { "cmd-shift-e" } else { "ctrl-shift-e" };
    pub const SETTINGS: &str = if cfg!(target_os = "macos") { "cmd-," } else { "ctrl-," };
    pub const EXTENSIONS: &str = if cfg!(target_os = "macos") { "cmd-shift-x" } else { "ctrl-shift-x" };
    pub const PALETTE: &str = if cfg!(target_os = "macos") { "cmd-shift-p" } else { "ctrl-shift-p" };
    pub const FONT_BIGGER: &str = if cfg!(target_os = "macos") { "cmd-=" } else { "ctrl-=" };
    pub const FONT_SMALLER: &str = if cfg!(target_os = "macos") { "cmd--" } else { "ctrl--" };
    pub const FONT_RESET: &str = if cfg!(target_os = "macos") { "cmd-0" } else { "ctrl-0" };
    pub const FIND: &str = if cfg!(target_os = "macos") { "cmd-f" } else { "ctrl-shift-f" };
    pub const COPY: &str = if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-shift-c" };
    pub const PASTE: &str = if cfg!(target_os = "macos") { "cmd-v" } else { "ctrl-v" };
}
