#[cfg(target_os = "macos")]
use std::time::{Duration, Instant};
#[cfg(target_os = "macos")]
use tauri::{AppHandle, Manager, Runtime};

#[cfg(target_os = "macos")]
const GIVEN_WITHIN: Duration = Duration::from_secs(1);
#[cfg(target_os = "macos")]
const LOOKS_EVERY: Duration = Duration::from_millis(15);

pub fn open_besides<'a>(
    windows: impl IntoIterator<Item = (&'a str, bool)>,
    leaving: &[&str],
) -> bool {
    windows
        .into_iter()
        .any(|(label, visible)| visible && !leaving.contains(&label))
}

#[cfg(target_os = "macos")]
fn any_open<R: Runtime>(app: &AppHandle<R>, leaving: &[&str]) -> bool {
    let windows = app.webview_windows();
    open_besides(
        windows
            .iter()
            .map(|(label, window)| (label.as_str(), window.is_visible().unwrap_or(false))),
        leaving,
    )
}

// macOS leaves an app in front after its last window closes; only hiding it wakes the one before
#[cfg(target_os = "macos")]
pub fn give_back<R: Runtime>(app: &AppHandle<R>) {
    if cp_mac_sys::frontmost::is_ours_in_front() && !any_open(app, &[]) {
        let _ = app.hide();
    }
}

#[cfg(target_os = "macos")]
pub fn wait_given_back<R: Runtime>(app: &AppHandle<R>) {
    let leaving = [crate::welcome::LABEL, crate::ready::LABEL];
    let until = Instant::now() + GIVEN_WITHIN;
    while cp_mac_sys::frontmost::ahead() == 0 && !any_open(app, &leaving) && Instant::now() < until
    {
        std::thread::sleep(LOOKS_EVERY);
    }
}

// a window opened while the app is hidden stays unseen
#[cfg(target_os = "macos")]
pub fn take<R: Runtime>(app: &AppHandle<R>) {
    let _ = app.show();
}

#[cfg(test)]
#[path = "front_test.rs"]
mod tests;
