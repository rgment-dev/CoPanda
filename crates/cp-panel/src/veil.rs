use crate::Panel;
use raw_window_handle::RawWindowHandle;
use slint::ComponentHandle;
use std::time::Duration;

const DRAWN_AT_MOST_IN: Duration = Duration::from_millis(250);

thread_local! {
    static VEIL: Veil = Veil::default();
}

#[derive(Default)]
struct Veil {
    lifts: slint::Timer,
}

impl Veil {
    fn fall(&self, cloak: impl Fn(bool) -> bool + 'static) {
        if !cloak(true) {
            return;
        }
        self.lifts
            .start(slint::TimerMode::SingleShot, DRAWN_AT_MOST_IN, move || {
                if !cloak(false) {
                    crate::note::note("Windows would not uncover the panel");
                }
            });
    }

    // the window is told before it draws, and a timer waits for that drawing to be over
    fn drawing(&self) {
        if self.lifts.running() {
            self.lifts.set_interval(Duration::ZERO);
        }
    }
}

// over the material, a window shown before its first drawing is seen empty
pub fn fall(ui: &Panel) {
    if ui.window().is_visible() || !ui.global::<crate::Theme>().get_glass() {
        return;
    }
    if let Some(handle) = crate::app::handle_of(ui.window()) {
        VEIL.with(|veil| veil.fall(move |cloaked| cloak(handle, cloaked)));
    }
}

pub fn drawing() {
    VEIL.with(Veil::drawing);
}

#[cfg(target_os = "windows")]
fn cloak(handle: RawWindowHandle, cloaked: bool) -> bool {
    let RawWindowHandle::Win32(win32) = handle else {
        return false;
    };
    cp_win_sys::backdrop::cloak(win32.hwnd.get(), cloaked)
}

#[cfg(not(target_os = "windows"))]
fn cloak(_handle: RawWindowHandle, _cloaked: bool) -> bool {
    false
}

#[cfg(test)]
#[path = "veil_test.rs"]
mod tests;
