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

/// A resumable AI conversation across any supported CLI coding agent (`agy`, `claude`, `gemini`, `codex`).
#[derive(Clone, Debug)]
pub struct AiSession {
    pub agent: &'static str,
    pub id: String,
    pub title: String,
    pub project_name: Option<String>,
    pub project_dir: Option<PathBuf>,
    pub resume_cmd: String,
    pub active: bool,
    pub sort_key: u64,
}

/// Unified cached history of AI sessions across all agents, refreshed off the UI thread.
#[derive(Default)]
pub struct AiHistory {
    pub list: Vec<AiSession>,
    pub loading: bool,
}

impl Global for AiHistory {}

pub fn ai_history(cx: &App) -> &[AiSession] {
    cx.try_global::<AiHistory>().map(|h| h.list.as_slice()).unwrap_or_default()
}

pub fn refresh_ai_history(cx: &mut App) {
    cx.default_global::<AiHistory>().loading = true;
    let task = cx.background_executor().spawn(async { list_all_ai_sessions() });
    cx.spawn(async move |cx| {
        let list = task.await;
        let _ = cx.update(|cx| {
            cx.set_global(AiHistory { list, loading: false });
            cx.refresh_windows();
        });
    })
    .detach();
}

fn clean_session_title(raw: &str) -> String {
    let first = raw.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let single: String = first.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single.chars();
    let truncated: String = chars.by_ref().take(76).collect();
    if chars.next().is_some() { format!("{truncated}…") } else { truncated }
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

fn file_mtime_ms(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn list_claude_sessions(home: &Path) -> Vec<AiSession> {
    let path = home.join(".claude").join("history.jsonl");
    let Ok(text) = std::fs::read_to_string(&path) else { return Vec::new() };
    let mut by_id: std::collections::HashMap<String, (String, Option<PathBuf>, u64)> = std::collections::HashMap::new();
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let Some(sid) = v.get("sessionId").and_then(|x| x.as_str()).filter(|s| !s.is_empty()) else { continue };
        let ts = v.get("timestamp").and_then(|x| x.as_u64()).unwrap_or(0);
        let display = v.get("display").and_then(|x| x.as_str()).unwrap_or("");
        let title = clean_session_title(display);
        let proj = v.get("project").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(PathBuf::from);
        let entry = by_id.entry(sid.to_string()).or_insert_with(|| (String::new(), None, 0));
        if entry.0.is_empty() && !title.is_empty() {
            entry.0 = title;
        }
        if proj.is_some() {
            entry.1 = proj;
        }
        if ts > entry.2 {
            entry.2 = ts;
        }
    }
    by_id
        .into_iter()
        .map(|(id, (title, project_dir, ts))| {
            let project_name = project_dir
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned());
            let clean_title = if title.is_empty() { id.get(..8).unwrap_or(&id).to_string() } else { title };
            AiSession {
                agent: "claude",
                resume_cmd: format!("claude --resume {id}"),
                id,
                title: clean_title,
                project_name,
                project_dir,
                active: false,
                sort_key: ts,
            }
        })
        .collect()
}

fn list_gemini_sessions(home: &Path) -> Vec<AiSession> {
    let tmp_dir = home.join(".gemini").join("tmp");
    let Ok(projects) = std::fs::read_dir(&tmp_dir) else { return Vec::new() };
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    for proj in projects.flatten() {
        let chats = proj.path().join("chats");
        let Ok(entries) = std::fs::read_dir(&chats) else { continue };
        for ent in entries.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                files.push((file_mtime_ms(&p), p));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.truncate(40);
    let mut out = Vec::new();
    for (mtime, path) in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let Some(id) = v.get("sessionId").and_then(|x| x.as_str()).filter(|s| !s.is_empty()) else { continue };
        let title = v
            .get("messages")
            .and_then(|m| m.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|msg| {
                    (msg.get("type").and_then(|t| t.as_str()) == Some("user"))
                        .then(|| msg.get("content").and_then(|c| c.as_str()))
                        .flatten()
                        .map(clean_session_title)
                        .filter(|s| !s.is_empty())
                })
            })
            .unwrap_or_else(|| id.get(..8).unwrap_or(id).to_string());
        out.push(AiSession {
            agent: "gemini",
            resume_cmd: format!("gemini --resume {id}"),
            id: id.to_string(),
            title,
            project_name: None,
            project_dir: None,
            active: false,
            sort_key: mtime,
        });
    }
    out
}

fn list_codex_sessions(home: &Path) -> Vec<AiSession> {
    let root = home.join(".codex").join("sessions");
    if !root.is_dir() {
        return Vec::new();
    }
    let mut stack = vec![root];
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                files.push((file_mtime_ms(&p), p));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.truncate(30);
    let mut out = Vec::new();
    for (mtime, path) in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let mut sid: Option<String> = None;
        let mut cwd: Option<PathBuf> = None;
        let mut title = String::new();
        for line in text.lines().take(25) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            if sid.is_none() {
                sid = v
                    .get("payload")
                    .and_then(|p| p.get("id"))
                    .or_else(|| v.get("id"))
                    .and_then(|x| x.as_str())
                    .map(String::from);
            }
            if cwd.is_none() {
                cwd = v
                    .get("payload")
                    .and_then(|p| p.get("cwd"))
                    .and_then(|x| x.as_str())
                    .map(PathBuf::from);
            }
            if title.is_empty()
                && let Some(msg) = v.get("payload").and_then(|p| p.get("message")).and_then(|x| x.as_str())
            {
                title = clean_session_title(msg);
            }
        }
        let Some(id) = sid else { continue };
        let project_name = cwd.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
        let clean_title = if title.is_empty() { id.get(..8).unwrap_or(&id).to_string() } else { title };
        out.push(AiSession {
            agent: "codex",
            resume_cmd: format!("codex resume {id}"),
            id,
            title: clean_title,
            project_name,
            project_dir: cwd,
            active: false,
            sort_key: mtime,
        });
    }
    out
}

/// Aggregates resumable sessions from Antigravity CLI (`agy`), Claude Code (`claude`), Gemini CLI (`gemini`), and Codex CLI (`codex`).
pub fn list_all_ai_sessions() -> Vec<AiSession> {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let mut sessions = Vec::new();
    // 1. Antigravity CLI (`agy`) — active conversations first
    for (idx, (id, active, title)) in list_agy_conversations().into_iter().enumerate() {
        let clean_title = if title.is_empty() { id.get(..8).unwrap_or(&id).to_string() } else { title };
        sessions.push(AiSession {
            agent: "agy",
            resume_cmd: format!("agy --resume {id}"),
            id,
            title: clean_title,
            project_name: None,
            project_dir: None,
            active,
            sort_key: if active { u64::MAX } else { now_ms.saturating_sub(idx as u64 * 60_000) },
        });
    }
    if let Some(home) = user_home() {
        sessions.extend(list_claude_sessions(&home));
        sessions.extend(list_gemini_sessions(&home));
        sessions.extend(list_codex_sessions(&home));
    }
    sessions.sort_by(|a, b| b.sort_key.cmp(&a.sort_key));
    sessions.truncate(100);
    sessions
}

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

/// One saved Antigravity CLI conversation from `agy conversations list`: `(uuid, is_active, title)`.
pub fn list_agy_conversations() -> Vec<(String, bool, String)> {
    let mut cmd = std::process::Command::new("agy");
    cmd.args(["conversations", "list"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let Ok(out) = cmd.output() else { return Vec::new() };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut rows = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        // UUID lines start with 36-char hyphenated hex: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
        let Some(id) = trimmed.split_whitespace().next() else { continue };
        if id.len() != 36 || id.chars().filter(|&c| c == '-').count() != 4 {
            continue;
        }
        // Columns: ID  SIZE_VAL SIZE_UNIT  YYYY-MM-DD HH:MM  STATUS  TITLE...
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }
        let status = parts[5];
        let is_active = status.eq_ignore_ascii_case("active");
        let title = if parts.len() > 6 { parts[6..].join(" ") } else { String::new() };
        rows.push((id.to_string(), is_active, title));
    }
    rows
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
            text: "git status -sb; git diff --stat".into(),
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

/// Saves the given snippets list atomically to `%APPDATA%\phantom\snippets.toml`.
pub fn save_snippets(list: &[Snippet]) {
    let file = SnippetsFile { snippets: list.to_vec() };
    if let Ok(s) = toml::to_string_pretty(&file) {
        let _ = inal_ui::paths::write_atomic(&snippets_file(), s.as_bytes());
    }
}

/// Resets `%APPDATA%\phantom\snippets.toml` back to the built-in default AI prompts.
pub fn reset_snippets() {
    save_snippets(&default_snippets());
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

// ---- Windows Administrator / UAC elevation -------------------------------------------------------------------------

/// True when PhantomTTY is running with elevated Administrator privileges (Windows UAC).
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::IsUserAnAdmin;
        unsafe { IsUserAnAdmin().as_bool() }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Launches a new elevated PhantomTTY window (Administrator via Windows UAC) in `cwd`.
pub fn open_as_admin(cwd: Option<&Path>) {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{PCWSTR, w};
        let Ok(exe) = std::env::current_exe() else { return };
        let wide = |s: &std::ffi::OsStr| -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() };
        let file = wide(exe.as_os_str());
        let params_str = cwd.map(|d| format!("--cwd \"{}\"", d.display())).unwrap_or_default();
        let params = wide(std::ffi::OsStr::new(&params_str));
        let dir = cwd.map(|d| wide(d.as_os_str()));
        unsafe {
            let _ = ShellExecuteW(
                None,
                w!("runas"),
                PCWSTR(file.as_ptr()),
                if params_str.is_empty() { PCWSTR::null() } else { PCWSTR(params.as_ptr()) },
                dir.as_ref().map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = cwd;
    }
}

/// Returns the root top-level HWND currently under the mouse cursor (0 on non-Windows or if none).
pub fn cursor_root_hwnd() -> isize {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, GetCursorPos, WindowFromPoint};
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return 0;
        }
        let hwnd = unsafe { WindowFromPoint(pt) };
        if hwnd.0.is_null() {
            return 0;
        }
        let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
        if !root.0.is_null() { root.0 as isize } else { hwnd.0 as isize }
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// Signals an already-running Phantom instance to open a fresh 1-tab window (returns `true` if delivered).
pub fn signal_existing_instance() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{EVENT_MODIFY_STATE, OpenEventW, SetEvent};
        use windows::core::w;
        if let Ok(ev) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\phantom.new_window")) } {
            let ok = unsafe { SetEvent(ev) }.is_ok();
            unsafe {
                let _ = CloseHandle(ev);
            }
            return ok;
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Listens for `signal_existing_instance()` wakeups on a 0%-CPU parked thread (Windows).
pub fn watch_new_window_requests() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (tx, rx) = futures::channel::mpsc::unbounded();
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
        use windows::core::w;
        if let Ok(ev) = unsafe { CreateEventW(None, false, false, w!("Local\\phantom.new_window")) } {
            let raw = ev.0 as usize;
            std::thread::spawn(move || {
                let handle = windows::Win32::Foundation::HANDLE(raw as *mut std::ffi::c_void);
                loop {
                    unsafe {
                        let _ = WaitForSingleObject(handle, INFINITE);
                    }
                    if tx.unbounded_send(()).is_err() {
                        break;
                    }
                }
            });
        }
    }
    #[cfg(not(windows))]
    let _ = tx;
    rx
}
