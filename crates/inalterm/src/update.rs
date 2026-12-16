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
