//! The app's actions and their default keys (Windows Terminal and VS Code habits). They live in the "Workspace" key
//! context (the main window's root), so a focused terminal still gets every key that is not bound here. Ctrl+W is the
//! shell's (delete a word) while a terminal has the keyboard, and closes a page tab elsewhere.

use std::path::PathBuf;

use gpui_kit::{App, KeyBinding, NoAction};

gpui_kit::actions!(
    inalterm,
    [
        NewTab,
        NewWslTab,
        CycleVisualEffect,
        LaunchAiAgent,
        AiSnippets,
        AiWorkspace,
        CopyLastOutput,
        SendToAiPane,
        AgyHistory,
        ToggleZenMode,
        CheckForUpdates,
        ShowWhatsNew,
        ReloadKeybindings,
        NewWindow,
        NewAdminWindow,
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
        Tab1,
        Tab2,
        Tab3,
        Tab4,
        Tab5,
        Tab6,
        Tab7,
        Tab8,
        Tab9,
        MoveTabLeft,
        MoveTabRight,
        MoveTabToNewWindow,
        MoveTabToOtherWindow,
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

pub const CONTEXT: &str = "Workspace";

pub fn bind_keys(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-t", NewTab, c),
        KeyBinding::new("ctrl-shift-u", NewWslTab, c),
        KeyBinding::new("ctrl-shift-g", CycleVisualEffect, c),
        KeyBinding::new("ctrl-shift-a", LaunchAiAgent, c),
        KeyBinding::new("ctrl-shift-k", AiSnippets, c),
        KeyBinding::new("ctrl-shift-l", AiWorkspace, c),
        KeyBinding::new("ctrl-shift-y", CopyLastOutput, c),
        KeyBinding::new("ctrl-shift-i", SendToAiPane, c),
        KeyBinding::new("ctrl-shift-h", AgyHistory, c),
        KeyBinding::new("ctrl-shift-z", ToggleZenMode, c),
        KeyBinding::new("ctrl-shift-n", NewWindow, c),
        KeyBinding::new("ctrl-shift-m", MoveTabToNewWindow, c),
        KeyBinding::new("ctrl-shift-j", MoveTabToOtherWindow, c),
        KeyBinding::new("ctrl-shift-w", ClosePane, c),
        KeyBinding::new("ctrl-w", ClosePane, c),
        // Windows Terminal + Ghostty split shortcuts
        KeyBinding::new("alt-shift-=", SplitRight, c),
        KeyBinding::new("alt-shift-+", SplitRight, c),
        KeyBinding::new("alt-+", SplitRight, c),
        KeyBinding::new("ctrl-shift-o", SplitRight, c),
        KeyBinding::new("alt-shift--", SplitDown, c),
        KeyBinding::new("alt-shift-_", SplitDown, c),
        KeyBinding::new("alt-_", SplitDown, c),
        KeyBinding::new("alt-shift-d", SplitDown, c),
        KeyBinding::new("ctrl-shift-d", SplitRight, c),
        KeyBinding::new("alt-left", FocusLeft, c),
        KeyBinding::new("alt-right", FocusRight, c),
        KeyBinding::new("alt-up", FocusUp, c),
        KeyBinding::new("alt-down", FocusDown, c),
        KeyBinding::new("ctrl-tab", NextTab, c),
        KeyBinding::new("ctrl-shift-tab", PrevTab, c),
        KeyBinding::new("ctrl-pagedown", NextTab, c),
        KeyBinding::new("ctrl-pageup", PrevTab, c),
        KeyBinding::new("ctrl-1", Tab1, c),
        KeyBinding::new("ctrl-2", Tab2, c),
        KeyBinding::new("ctrl-3", Tab3, c),
        KeyBinding::new("ctrl-4", Tab4, c),
        KeyBinding::new("ctrl-5", Tab5, c),
        KeyBinding::new("ctrl-6", Tab6, c),
        KeyBinding::new("ctrl-7", Tab7, c),
        KeyBinding::new("ctrl-8", Tab8, c),
        KeyBinding::new("ctrl-9", Tab9, c),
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
    apply_custom_keys(cx);
}

pub fn keybindings_file() -> PathBuf {
    inal_ui::paths::data_dir().join("keybindings.toml")
}

/// Customizable actions shown in Settings › Shortcuts: `(group, toml_key, label, default_shortcut)`.
pub const BINDABLE: &[(&str, &str, &str, &str)] = &[
    ("AI & Workflow", "launch_ai_agent", "Launch AI Agent", "ctrl-shift-a"),
    ("AI & Workflow", "send_to_ai_pane", "Send selection/output to AI pane", "ctrl-shift-i"),
    ("AI & Workflow", "agy_history", "AI Sessions History (All Agents)", "ctrl-shift-h"),
    ("AI & Workflow", "ai_snippets", "AI Snippets / Quick Prompts", "ctrl-shift-k"),
    ("AI & Workflow", "ai_workspace", "AI Split Workspace", "ctrl-shift-l"),
    ("AI & Workflow", "copy_last_output", "Copy last 100 lines (AI)", "ctrl-shift-y"),
    ("AI & Workflow", "zen_mode", "Toggle AI Focus / Zen mode", "ctrl-shift-z"),
    ("Tabs & Windows", "new_tab", "New tab", "ctrl-shift-t"),
    ("Tabs & Windows", "new_wsl_tab", "New WSL Ubuntu tab", "ctrl-shift-u"),
    ("Tabs & Windows", "close_tab", "Close tab", "ctrl-shift-w"),
    ("Tabs & Windows", "move_tab_new_window", "Move tab to new window", "ctrl-shift-m"),
    ("Tabs & Windows", "move_tab_other_window", "Move tab to other window", "ctrl-shift-j"),
    ("Panes & Interface", "split_right", "Split pane right", "alt-shift-="),
    ("Panes & Interface", "split_down", "Split pane down", "alt-shift--"),
    ("Panes & Interface", "toggle_sidebar", "Toggle file tree", "ctrl-shift-b"),
    ("Panes & Interface", "command_palette", "Command palette", "ctrl-shift-p"),
    ("Panes & Interface", "cycle_shader", "Cycle Phantom Shader FX", "ctrl-shift-g"),
    ("Panes & Interface", "settings", "Settings", "ctrl-,"),
];

/// Returns user-defined shortcut overrides from `%APPDATA%\phantom\keybindings.toml`.
pub fn current_overrides() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let Ok(text) = std::fs::read_to_string(keybindings_file()) else { return map };
    let Ok(table) = text.parse::<toml::Table>() else { return map };
    for (k, v) in table {
        if let Some(s) = v.as_str() {
            map.insert(k, s.trim().to_string());
        }
    }
    map
}

/// Saves a single shortcut override (`Some("ctrl-alt-t")`) or resets it to default (`None`) and applies it live.
pub fn set_custom_key(action: &str, key: Option<&str>, cx: &mut App) {
    let path = keybindings_file();
    let mut table = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .unwrap_or_default();
    match key {
        Some(k) => {
            table.insert(action.to_string(), toml::Value::String(k.to_string()));
        }
        None => {
            table.remove(action);
        }
    }
    let header = "# PhantomTTY custom keyboard shortcuts\n# Edit in Settings > Shortcuts or directly here.\n\n";
    let body = toml::to_string_pretty(&table).unwrap_or_default();
    let _ = inal_ui::paths::write_atomic(&path, format!("{header}{body}").as_bytes());
    apply_custom_keys(cx);
}

/// Resets every custom shortcut override in `%APPDATA%\phantom\keybindings.toml` and reloads bindings live.
pub fn reset_all_custom_keys(cx: &mut App) {
    let header = "# PhantomTTY custom keyboard shortcuts\n# Edit in Settings > Shortcuts or directly here.\n\n";
    let _ = inal_ui::paths::write_atomic(&keybindings_file(), header.as_bytes());
    apply_custom_keys(cx);
}

/// Splits a GPUI keybinding string (e.g. `"ctrl-shift-t"`, `"alt-shift--"`, `"ctrl-,"`) into pretty keycap labels.
pub fn pretty_key_tokens(ks: &str) -> Vec<String> {
    let mut rest = ks.trim();
    let mut tokens = Vec::new();
    loop {
        if let Some(r) = rest.strip_prefix("ctrl-") {
            tokens.push("Ctrl".to_string());
            rest = r;
        } else if let Some(r) = rest.strip_prefix("shift-") {
            tokens.push("Shift".to_string());
            rest = r;
        } else if let Some(r) = rest.strip_prefix("alt-") {
            tokens.push("Alt".to_string());
            rest = r;
        } else if let Some(r) = rest.strip_prefix("cmd-").or_else(|| rest.strip_prefix("super-")).or_else(|| rest.strip_prefix("win-")) {
            tokens.push(if cfg!(target_os = "macos") { "⌘" } else { "Win" }.to_string());
            rest = r;
        } else {
            break;
        }
    }
    if !rest.is_empty() {
        let pretty = match rest.to_lowercase().as_str() {
            "left" => "←".to_string(),
            "right" => "→".to_string(),
            "up" => "↑".to_string(),
            "down" => "↓".to_string(),
            "enter" | "return" => "↵".to_string(),
            "escape" | "esc" => "Esc".to_string(),
            "backspace" => "⌫".to_string(),
            "delete" => "Del".to_string(),
            "space" => "Space".to_string(),
            "tab" => "Tab".to_string(),
            "pageup" => "PgUp".to_string(),
            "pagedown" => "PgDn".to_string(),
            "home" => "Home".to_string(),
            "end" => "End".to_string(),
            other if other.len() == 1 => other.to_uppercase(),
            other if other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()) => other.to_uppercase(),
            other => {
                let mut ch = other.chars();
                match ch.next() {
                    Some(c) => format!("{}{}", c.to_uppercase(), ch.as_str()),
                    None => String::new(),
                }
            }
        };
        tokens.push(pretty);
    }
    tokens
}

/// Formats a pressed GPUI `Keystroke` as a keybinding string (e.g. `"ctrl-shift-a"`), ignoring lone modifiers.
pub fn format_keystroke(ks: &gpui_kit::Keystroke) -> Option<String> {
    let k = ks.key.as_str();
    if matches!(k, "control" | "shift" | "alt" | "platform" | "super" | "meta" | "") {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    if ks.modifiers.control {
        parts.push("ctrl");
    }
    if ks.modifiers.alt {
        parts.push("alt");
    }
    if ks.modifiers.shift {
        parts.push("shift");
    }
    if ks.modifiers.platform {
        parts.push("cmd");
    }
    parts.push(k);
    Some(parts.join("-"))
}

const DEFAULT_KEYBINDINGS_TOML: &str = r#"# PhantomTTY custom keyboard shortcuts
# Uncomment and edit any shortcut below, then run "Reload keybindings" from Ctrl+Shift+P (or restart Phantom).
# Set a shortcut to "" to disable its default binding.
#
# new_tab = "ctrl-shift-t"
# new_wsl_tab = "ctrl-shift-u"
# launch_ai_agent = "ctrl-shift-a"
# ai_snippets = "ctrl-shift-k"
# ai_workspace = "ctrl-shift-l"
# copy_last_output = "ctrl-shift-y"
# cycle_shader = "ctrl-shift-g"
# split_right = "alt-shift-="
# split_down = "alt-shift--"
# close_tab = "ctrl-shift-w"
# toggle_sidebar = "ctrl-shift-b"
# focus_file_tree = "ctrl-shift-e"
# command_palette = "ctrl-shift-p"
# settings = "ctrl-,"
# extensions = "ctrl-shift-x"
# new_window = "ctrl-shift-n"
# move_tab_new_window = "ctrl-shift-m"
# move_tab_other_window = "ctrl-shift-j"
# toggle_zoom = "ctrl-shift-enter"
# zoom_in = "ctrl-="
# zoom_out = "ctrl--"
# zoom_reset = "ctrl-0"
"#;

/// Loads `%APPDATA%\phantom\keybindings.toml` (creating the commented template if missing) and applies overrides live.
pub fn apply_custom_keys(cx: &mut App) {
    let path = keybindings_file();
    if !path.exists() {
        let _ = inal_ui::paths::write_atomic(&path, DEFAULT_KEYBINDINGS_TOML.as_bytes());
        return;
    }
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let Ok(table) = text.parse::<toml::Table>() else {
        log::warn!("keybindings.toml: invalid TOML syntax");
        return;
    };
    let pred = gpui_kit::KeyBindingContextPredicate::parse(CONTEXT).ok().map(std::rc::Rc::new);
    let mut bindings: Vec<KeyBinding> = Vec::new();
    for (name, val) in table {
        let Some(key) = val.as_str() else { continue };
        let key = key.trim();
        let make_binding = |default_key: &str, make: fn() -> Box<dyn gpui_kit::Action>| -> Option<KeyBinding> {
            let (ks, act): (&str, Box<dyn gpui_kit::Action>) = if key.is_empty() {
                (default_key, Box::new(NoAction))
            } else {
                (key, make())
            };
            match KeyBinding::load(ks, act, pred.clone(), false, None, cx) {
                Ok(b) => Some(b),
                Err(e) => {
                    log::warn!("keybindings.toml: invalid key `{ks}` for `{name}`: {e}");
                    None
                }
            }
        };
        let b = match name.as_str() {
            "new_tab" => make_binding("ctrl-shift-t", || Box::new(NewTab)),
            "new_wsl_tab" => make_binding("ctrl-shift-u", || Box::new(NewWslTab)),
            "launch_ai_agent" => make_binding("ctrl-shift-a", || Box::new(LaunchAiAgent)),
            "ai_snippets" => make_binding("ctrl-shift-k", || Box::new(AiSnippets)),
            "ai_workspace" => make_binding("ctrl-shift-l", || Box::new(AiWorkspace)),
            "copy_last_output" => make_binding("ctrl-shift-y", || Box::new(CopyLastOutput)),
            "send_to_ai_pane" => make_binding("ctrl-shift-i", || Box::new(SendToAiPane)),
            "agy_history" => make_binding("ctrl-shift-h", || Box::new(AgyHistory)),
            "zen_mode" => make_binding("ctrl-shift-z", || Box::new(ToggleZenMode)),
            "cycle_shader" => make_binding("ctrl-shift-g", || Box::new(CycleVisualEffect)),
            "split_right" => make_binding("alt-shift-=", || Box::new(SplitRight)),
            "split_down" => make_binding("alt-shift--", || Box::new(SplitDown)),
            "close_tab" => make_binding("ctrl-shift-w", || Box::new(ClosePane)),
            "toggle_sidebar" => make_binding("ctrl-shift-b", || Box::new(ToggleSidebar)),
            "focus_file_tree" => make_binding("ctrl-shift-e", || Box::new(FocusFileTree)),
            "command_palette" => make_binding("ctrl-shift-p", || Box::new(CommandPalette)),
            "settings" => make_binding("ctrl-,", || Box::new(OpenSettings)),
            "extensions" => make_binding("ctrl-shift-x", || Box::new(OpenExtensions)),
            "new_window" => make_binding("ctrl-shift-n", || Box::new(NewWindow)),
            "move_tab_new_window" => make_binding("ctrl-shift-m", || Box::new(MoveTabToNewWindow)),
            "move_tab_other_window" => make_binding("ctrl-shift-j", || Box::new(MoveTabToOtherWindow)),
            "toggle_zoom" => make_binding("ctrl-shift-enter", || Box::new(ToggleZoom)),
            "zoom_in" => make_binding("ctrl-=", || Box::new(ZoomIn)),
            "zoom_out" => make_binding("ctrl--", || Box::new(ZoomOut)),
            "zoom_reset" => make_binding("ctrl-0", || Box::new(ZoomReset)),
            _ => None,
        };
        if let Some(b) = b {
            bindings.push(b);
        }
    }
    if !bindings.is_empty() {
        cx.bind_keys(bindings);
    }
}

/// The key text for a binding as shown in tooltips and the palette (gpui's spelling, `widgets::kbd_hint` draws it).
pub mod hints {
    pub const NEW_TAB: &str = "ctrl-shift-t";
    pub const NEW_WSL: &str = "ctrl-shift-u";
    pub const CYCLE_FX: &str = "ctrl-shift-g";
    pub const AI_AGENT: &str = "ctrl-shift-a";
    pub const AI_SNIPPETS: &str = "ctrl-shift-k";
    pub const AI_WORKSPACE: &str = "ctrl-shift-l";
    pub const COPY_LAST: &str = "ctrl-shift-y";
    pub const SEND_TO_AI: &str = "ctrl-shift-i";
    pub const AGY_HISTORY: &str = "ctrl-shift-h";
    pub const ZEN_MODE: &str = "ctrl-shift-z";
    pub const NEW_WINDOW: &str = "ctrl-shift-n";
    pub const MOVE_TAB_WINDOW: &str = "ctrl-shift-m";
    pub const MOVE_TAB_OTHER: &str = "ctrl-shift-j";
    pub const CLOSE: &str = "ctrl-shift-w";
    pub const SPLIT_RIGHT: &str = "alt-shift-=";
    pub const SPLIT_DOWN: &str = "alt-shift--";
    pub const FOCUS_LEFT: &str = "alt-left";
    pub const FOCUS_RIGHT: &str = "alt-right";
    pub const FOCUS_UP: &str = "alt-up";
    pub const FOCUS_DOWN: &str = "alt-down";
    pub const NEXT_TAB: &str = "ctrl-tab";
    pub const PREV_TAB: &str = "ctrl-shift-tab";
    pub const ZOOM: &str = "ctrl-shift-enter";
    pub const TOGGLE_SIDEBAR: &str = "ctrl-shift-b";
    pub const FILE_TREE: &str = "ctrl-shift-e";
    pub const SETTINGS: &str = "ctrl-,";
    pub const EXTENSIONS: &str = "ctrl-shift-x";
    pub const PALETTE: &str = "ctrl-shift-p";
    pub const FONT_BIGGER: &str = "ctrl-=";
    pub const FONT_SMALLER: &str = "ctrl--";
    pub const FONT_RESET: &str = "ctrl-0";
    pub const FIND: &str = "ctrl-shift-f";
    pub const COPY: &str = "ctrl-shift-c";
    pub const PASTE: &str = "ctrl-v";
}
