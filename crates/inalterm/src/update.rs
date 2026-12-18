//! Updates for PhantomTTY (Velopack, from `https://github.com/LQuatre/PhantomTTY`).
//!
//! Exposes a global `UpdateStatus` so the title bar can show a prominent "Update vX.Y.Z" pill
//! as soon as a newer release is downloaded, letting the user force-apply and restart in one click,
//! plus a manual `check_now` command from the Command Palette.

use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use gpui_kit::{App, Global};
use velopack::sources::{FileSource, GithubSource};
use velopack::{UpdateCheck, UpdateInfo, UpdateManager, VelopackApp};

const REPO: &str = "https://github.com/LQuatre/PhantomTTY";
/// The first check waits until the window is up and the shell has started.
const FIRST_CHECK: Duration = Duration::from_secs(15);
const EVERY: Duration = Duration::from_secs(4 * 60 * 60);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    Downloading(String),
    Ready(String),
    UpToDate,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateStatus {
    pub state: UpdateState,
}

impl Global for UpdateStatus {}

static PENDING_INFO: LazyLock<Mutex<Option<UpdateInfo>>> = LazyLock::new(|| Mutex::new(None));

/// Velopack's install, update and uninstall hooks, plus applying a downloaded update when alone.
/// Returns `true` when this is the only running Phantom process.
pub fn startup() -> bool {
    let alone = only_phantom_running();
    VelopackApp::build().set_auto_apply_on_startup(alone).run();
    alone
}

pub fn init(cx: &mut App) {
    cx.set_global(UpdateStatus::default());
    // Background periodic check loop
    cx.spawn(async move |cx| {
        cx.background_executor().timer(FIRST_CHECK).await;
        loop {
            run_check(cx, false).await;
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Trigger an immediate update check (e.g. from the Command Palette).
pub fn check_now(cx: &mut App) {
    cx.spawn(async move |cx| {
        run_check(cx, true).await;
    })
    .detach();
}

/// Force-apply the downloaded update and restart Phantom immediately.
pub fn apply_and_restart() {
    let info = PENDING_INFO.lock().ok().and_then(|g| g.clone());
    if let (Some(um), Some(info)) = (manager(), info) {
        let _ = um.apply_updates_and_restart(&info.TargetFullRelease);
    }
}

/// The version of a downloaded update waiting to be applied (if any).
pub fn pending_version() -> Option<String> {
    PENDING_INFO.lock().ok().and_then(|g| g.as_ref().map(|i| i.TargetFullRelease.Version.clone()))
}

/// Asks Velopack to apply the downloaded update once this process has ended, and start Phantom again after it
/// (the session host is outside the install folder: running shells keep running through the update).
pub fn apply_when_closed() -> Result<(), String> {
    let info = PENDING_INFO.lock().ok().and_then(|g| g.clone()).ok_or("no update is waiting")?;
    let um = manager().ok_or("not an installed copy")?;
    um.wait_exit_then_apply_updates(&info.TargetFullRelease, true, true, Vec::<String>::new()).map_err(|e| e.to_string())
}

/// A newer add-on copy installed next to this one (`<root>\<version>\phantom.exe`), if any.
pub fn newer_sibling() -> Option<(String, std::path::PathBuf)> {
    None
}

async fn run_check(cx: &mut gpui_kit::AsyncApp, show_status: bool) {
    if show_status {
        let _ = cx.update(|cx| set_state(UpdateState::Checking, cx));
    }
    let check_res = cx
        .background_executor()
        .spawn(async move {
            let um = manager()?;
            match um.check_for_updates() {
                Ok(UpdateCheck::UpdateAvailable(info)) => Some(Ok(info)),
                Ok(_) => Some(Err(false)),
                Err(e) => {
                    log::warn!("update check: {e}");
                    Some(Err(true))
                }
            }
        })
        .await;

    match check_res {
        Some(Ok(info)) => {
            let ver = info.TargetFullRelease.Version.clone();
            let _ = cx.update(|cx| set_state(UpdateState::Downloading(ver.clone()), cx));
            let info_clone = info.clone();
            let dl_ok = cx
                .background_executor()
                .spawn(async move {
                    let Some(um) = manager() else { return false };
                    match um.download_updates(&info_clone, None) {
                        Ok(()) => true,
                        Err(e) => {
                            log::warn!("update download: {e}");
                            false
                        }
                    }
                })
                .await;
            if dl_ok {
                if let Ok(mut g) = PENDING_INFO.lock() {
                    *g = Some(*info);
                }
                let _ = cx.update(|cx| set_state(UpdateState::Ready(ver), cx));
            } else if show_status {
                let _ = cx.update(|cx| set_state(UpdateState::Idle, cx));
            }
        }
        Some(Err(false)) => {
            if show_status {
                let _ = cx.update(|cx| set_state(UpdateState::UpToDate, cx));
                cx.background_executor().timer(Duration::from_secs(4)).await;
                let _ = cx.update(|cx| {
                    if cx.global::<UpdateStatus>().state == UpdateState::UpToDate {
                        set_state(UpdateState::Idle, cx);
                    }
                });
            }
        }
        _ => {
            if show_status {
                let _ = cx.update(|cx| set_state(UpdateState::Idle, cx));
            }
        }
    }
}

fn set_state(state: UpdateState, cx: &mut App) {
    cx.set_global(UpdateStatus { state });
    cx.refresh_windows();
}

/// The Velopack install this copy belongs to.
fn manager() -> Option<UpdateManager> {
    let made = match std::env::var_os("INALTERM_UPDATE_FEED") {
        Some(dir) => UpdateManager::new(FileSource::new(dir), None, None),
        None => UpdateManager::new(GithubSource::new(REPO, None, false), None, None),
    };
    made.ok()
}

#[cfg(windows)]
fn only_phantom_running() -> bool {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::core::w;
    match unsafe { CreateMutexW(None, false, w!("Local\\phantom.running")) } {
        Ok(_handle) => (unsafe { GetLastError() }) != ERROR_ALREADY_EXISTS,
        Err(_) => false,
    }
}

#[cfg(not(windows))]
fn only_phantom_running() -> bool {
    true
}

// ---- Live GitHub Release Notes for What's New modal ----------------------------------------------------------------

/// Cached release notes fetched from GitHub Releases (`(title, description)` pairs).
#[derive(Default)]
pub struct ReleaseNotes {
    pub items: Vec<(String, String)>,
    pub loading: bool,
    pub fetched: bool,
}

impl Global for ReleaseNotes {}

pub fn release_notes(cx: &App) -> &[(String, String)] {
    cx.try_global::<ReleaseNotes>().map(|r| r.items.as_slice()).unwrap_or_default()
}

/// Fetches release notes for the current version from GitHub Releases (falls back to `/releases/latest`) off the UI thread.
pub fn fetch_release_notes(cx: &mut App) {
    {
        let state = cx.default_global::<ReleaseNotes>();
        if state.loading || state.fetched {
            return;
        }
        state.loading = true;
    }
    let task = cx.background_executor().spawn(async { fetch_release_notes_blocking() });
    cx.spawn(async move |cx| {
        let items = task.await;
        let _ = cx.update(|cx| {
            let fetched = !items.is_empty();
            cx.set_global(ReleaseNotes { items, loading: false, fetched });
            cx.refresh_windows();
        });
    })
    .detach();
}

fn fetch_release_notes_blocking() -> Vec<(String, String)> {
    let agent = ureq::Agent::config_builder()
        .user_agent(format!("PhantomTTY/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .new_agent();
    let ver = env!("CARGO_PKG_VERSION");
    let urls = [
        format!("https://api.github.com/repos/LQuatre/PhantomTTY/releases/tags/v{ver}"),
        "https://api.github.com/repos/LQuatre/PhantomTTY/releases/latest".to_string(),
    ];
    for url in urls {
        let Ok(mut resp) = agent.get(&url).header("Accept", "application/vnd.github+json").call() else {
            continue;
        };
        let Ok(text) = resp.body_mut().read_to_string() else { continue };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        if let Some(body) = json.get("body").and_then(|b| b.as_str()) {
            let parsed = parse_release_markdown(body);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    Vec::new()
}

/// Parses GitHub release markdown bullets (`- **Title** — Description`, `- **Title**: Desc`, or `- Plain text`).
fn parse_release_markdown(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for raw in body.lines() {
        let line = raw.trim();
        let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else {
            continue;
        };
        let rest = rest.trim();
        if rest.is_empty() || rest.starts_with("**Full Changelog**") {
            continue;
        }
        let pair = if let Some(after_open) = rest.strip_prefix("**")
            && let Some(end_bold) = after_open.find("**")
        {
            let title = after_open[..end_bold].trim().trim_end_matches(':').to_string();
            let desc = after_open[end_bold + 2..]
                .trim()
                .trim_start_matches(['—', '–', '-', ':'])
                .trim()
                .to_string();
            (title, desc)
        } else {
            (rest.to_string(), String::new())
        };
        if !pair.0.is_empty() {
            out.push(pair);
            if out.len() >= 8 {
                break;
            }
        }
    }
    out
}
