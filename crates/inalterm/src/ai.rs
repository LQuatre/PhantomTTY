//! PhantomTTY AI Developer Suite:
//! - Detects installed AI coding CLI agents (`claude`, `agy`, `codex`, `gemini`, `opencode`, `aider`) off the UI thread.
//! - Queries Git branch + dirty state asynchronously for the status bar.
//! - Loads & seeds `%APPDATA%\phantom\snippets.toml` for one-keystroke AI prompts & dev commands.
//! - Plays a gentle system chime when an AI agent finishes or requests input in the background.

use std::path::{Path, PathBuf};

use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

/// An AI coding agent CLI detected on this machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiAgent {
    pub id: &'static str,
    pub name: &'static str,
    pub command: &'static str,
    pub installed: bool,
}

#[derive(Default)]
pub struct AiAgents {
    pub list: Vec<AiAgent>,
    pub ready: bool,
}

impl Global for AiAgents {}

const KNOWN_AGENTS: &[(&str, &str, &str)] = &[
    ("claude", "Claude Code", "claude"),
    ("agy", "Antigravity CLI", "agy"),
    ("codex", "Codex CLI", "codex"),
    ("gemini", "Gemini CLI", "gemini"),
    ("opencode", "OpenCode", "opencode"),
    ("aider", "Aider", "aider"),
];

pub fn init(cx: &mut App) {
    cx.set_global(AiAgents::default());
    let task = cx.background_executor().spawn(async { detect_agents() });
    cx.spawn(async move |cx| {
        let list = task.await;
        cx.update(|cx| {
            cx.set_global(AiAgents { list, ready: true });
            cx.refresh_windows();
        });
    })
    .detach();
}

pub fn agents(cx: &App) -> &[AiAgent] {
    cx.try_global::<AiAgents>().map(|a| a.list.as_slice()).unwrap_or_default()
}

/// First installed AI agent (for AI Split Workspace), falling back to `claude`.
pub fn preferred_agent(cx: &App) -> &'static str {
    agents(cx).iter().find(|a| a.installed).map(|a| a.command).unwrap_or("claude")
}

fn on_path(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    #[cfg(windows)]
    let exts = [".exe", ".cmd", ".bat", ".ps1", ""];
    #[cfg(not(windows))]
    let exts = [""];
    for dir in std::env::split_paths(&path) {
        for ext in exts {
            if dir.join(format!("{name}{ext}")).is_file() {
                return true;
            }
        }
    }
    false
}

fn detect_agents() -> Vec<AiAgent> {
    let mut out: Vec<AiAgent> = KNOWN_AGENTS
        .iter()
        .map(|&(id, name, command)| AiAgent { id, name, command, installed: on_path(command) })
        .collect();
    // Installed agents first
    out.sort_by_key(|a| !a.installed);
    out
}

// ---- Git branch & dirty status -------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitInfo {
    pub branch: String,
    pub dirty: bool,
}

/// Reads the Git branch and dirty flag for `dir`. Run on a background thread.
pub fn read_git_info(dir: &Path) -> Option<GitInfo> {
    if !dir.is_dir() {
        return None;
    }
    let run = |args: &[&str]| -> Option<String> {
        let mut cmd = std::process::Command::new("git");
        cmd.args(["--no-optional-locks"]).args(args).current_dir(dir);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let out = cmd.output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let branch = run(&["rev-parse", "--abbrev-ref", "HEAD"])?;
    if branch.is_empty() {
        return None;
    }
    let dirty = run(&["status", "--porcelain", "--untracked-files=normal"]).is_some_and(|s| !s.is_empty());
    Some(GitInfo { branch, dirty })
}

// ---- AI Snippets / Quick Prompts -----------------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snippet {
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub run: bool,
    #[serde(default)]
    pub keywords: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SnippetsFile {
    #[serde(default)]
    snippets: Vec<Snippet>,
}

pub fn snippets_file() -> PathBuf {
    inal_ui::paths::data_dir().join("snippets.toml")
}

fn default_snippets() -> Vec<Snippet> {
    vec![
        Snippet {
            name: "Git status & diff stat".into(),
            text: "git status -sb && git diff --stat".into(),
            run: true,
            keywords: "git status diff changes".into(),
        },
        Snippet {
            name: "AI Prompt: Review current git diff".into(),
            text: "Review the current git diff for bugs, security issues, and edge cases.".into(),
            run: false,
            keywords: "ai prompt review code diff".into(),
        },
        Snippet {
            name: "AI Prompt: Explain & fix last error".into(),
            text: "Explain the root cause of the error above and apply the cleanest fix.".into(),
            run: false,
            keywords: "ai prompt debug fix error".into(),
        },
        Snippet {
            name: "AI Prompt: Write tests for recent changes".into(),
            text: "Write focused unit tests covering the recent changes and run them.".into(),
            run: false,
            keywords: "ai prompt test unit".into(),
        },
        Snippet {
            name: "AI Prompt: Summarize architecture".into(),
            text: "Give me a concise map of this repository's architecture and entry points.".into(),
            run: false,
            keywords: "ai prompt architecture map".into(),
        },
        Snippet {
            name: "Run cargo test".into(),
            text: "cargo test".into(),
            run: true,
            keywords: "rust cargo test".into(),
        },
    ]
}

/// Loads `%APPDATA%\phantom\snippets.toml`, creating it with defaults if missing.
pub fn load_snippets() -> Vec<Snippet> {
    let path = snippets_file();
    if let Ok(text) = std::fs::read_to_string(&path)
        && let Ok(parsed) = toml::from_str::<SnippetsFile>(&text)
        && !parsed.snippets.is_empty()
    {
        return parsed.snippets;
    }
    let list = default_snippets();
    if !path.exists() {
        let file = SnippetsFile { snippets: list.clone() };
        if let Ok(s) = toml::to_string_pretty(&file) {
            let _ = inal_ui::paths::write_atomic(&path, s.as_bytes());
        }
    }
    list
}

// ---- Notification sound --------------------------------------------------------------------------------------------

pub fn play_notify_sound() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Diagnostics::Debug::MessageBeep;
        use windows::Win32::UI::WindowsAndMessaging::MB_ICONASTERISK;
        unsafe {
            let _ = MessageBeep(MB_ICONASTERISK);
        }
    }
}
