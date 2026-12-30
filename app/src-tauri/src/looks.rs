use cp_config::Tone;
use tauri::window::Color;
use tauri::{AppHandle, Manager, Runtime, Theme, WebviewWindowBuilder};

const WINDOWS: [&str; 3] = ["main", "welcome", "ready"];

fn chosen() -> (Option<Theme>, Tone) {
    let Ok(kept) = crate::settings::settings() else {
        return (None, Tone::default());
    };
    let theme = match kept.theme {
        cp_config::Theme::Light => Some(Theme::Light),
        cp_config::Theme::Dark => Some(Theme::Dark),
        cp_config::Theme::System => None,
    };
    (theme, kept.tone)
}

fn system_is_light() -> bool {
    #[cfg(target_os = "macos")]
    return cp_mac_sys::theme::wants_light().unwrap_or(true);
    #[cfg(target_os = "windows")]
    return cp_win_sys::theme::wants_light().unwrap_or(true);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    true
}

fn ground(chosen: Option<Theme>, tone: Tone) -> Color {
    let light = match chosen {
        Some(Theme::Dark) => false,
        Some(_) => true,
        None => system_is_light(),
    };
    let [_, red, green, blue] = cp_config::palette::ground(tone, light)
        .background
        .to_be_bytes();
    Color(red, green, blue, 0xFF)
}

pub fn dressed<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    let (theme, tone) = chosen();
    builder.theme(theme).background_color(ground(theme, tone))
}

#[cfg(target_os = "windows")]
pub const BADGE: &[u8] = include_bytes!("../icons/small.ico");

#[cfg(target_os = "windows")]
pub fn badged<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as isize;
    cp_win_sys::badge::wear(raw, BADGE);
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::ScaleFactorChanged { .. }) {
            cp_win_sys::badge::wear(raw, BADGE);
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn badged<R: Runtime>(_window: &tauri::WebviewWindow<R>) {}

pub fn wear<R: Runtime>(app: &AppHandle<R>) {
    let (theme, tone) = chosen();
    for label in WINDOWS {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_theme(theme);
            let _ = window.set_background_color(Some(ground(theme, tone)));
        }
    }
}
