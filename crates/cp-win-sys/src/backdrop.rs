use std::sync::OnceLock;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_CLOAK,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DEFAULT, DWMWCP_ROUND, DWMWINDOWATTRIBUTE, DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WS_SYSMENU,
};
use windows::core::BOOL;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const THE_SYSTEM: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const THE_COLORS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const FIRST_WITH_ACRYLIC: u32 = 22_621;
const BASIC_RENDER: (u32, u32) = (0x1414, 0x008C);

const WHOLE: MARGINS = MARGINS {
    cxLeftWidth: -1,
    cxRightWidth: -1,
    cyTopHeight: -1,
    cyBottomHeight: -1,
};
const NOTHING: MARGINS = MARGINS {
    cxLeftWidth: 0,
    cxRightWidth: 0,
    cyTopHeight: 0,
    cyBottomHeight: 0,
};

pub fn acrylic_is_worn_here() -> bool {
    has_acrylic(build()) && transparency_is_on() && has_a_graphics_card()
}

fn has_acrylic(build: Option<u32>) -> bool {
    build.is_some_and(|build| build >= FIRST_WITH_ACRYLIC)
}

fn build() -> Option<u32> {
    let said: String = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(THE_SYSTEM)
        .ok()?
        .get_value("CurrentBuildNumber")
        .ok()?;
    said.trim().parse().ok()
}

fn transparency_is_on() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(THE_COLORS)
        .and_then(|colors| colors.get_value::<u32, _>("EnableTransparency"))
        .map_or(true, |said| said != 0)
}

// only a yes is kept: while a driver is being updated the card is gone, and it comes back
fn has_a_graphics_card() -> bool {
    static SEEN: OnceLock<()> = OnceLock::new();
    if SEEN.get().is_some() {
        return true;
    }
    let Ok(adapters) = adapters() else {
        return true;
    };
    let found = adapters
        .iter()
        .any(|one| is_a_card(one.VendorId, one.DeviceId, one.Flags));
    if found {
        let _ = SEEN.set(());
    }
    found
}

fn adapters() -> windows::core::Result<Vec<DXGI_ADAPTER_DESC1>> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
    Ok((0..)
        .map_while(|at| unsafe { factory.EnumAdapters1(at) }.ok())
        .filter_map(|adapter| unsafe { adapter.GetDesc1() }.ok())
        .collect())
}

// without a card Windows draws with its own basic driver, and acrylic is then a flat gray
fn is_a_card(vendor: u32, device: u32, flags: u32) -> bool {
    (vendor, device) != BASIC_RENDER && flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0
}

pub fn wear_acrylic(window: isize, dark: bool) -> bool {
    without_system_menu(window);
    in_dark(window, dark);
    set(window, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND);
    framed(window, &WHOLE) && backed(window, DWMSBT_TRANSIENTWINDOW)
}

pub fn take_off_acrylic(window: isize, dark: bool) -> bool {
    in_dark(window, dark);
    set(window, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_DEFAULT);
    let framed = framed(window, &NOTHING);
    backed(window, DWMSBT_NONE) && framed
}

// a cloaked window is shown, drawn and given the keys like any other, but nobody sees it
pub fn cloak(window: isize, cloaked: bool) -> bool {
    set(window, DWMWA_CLOAK, &BOOL::from(cloaked))
}

fn handle(window: isize) -> HWND {
    HWND(window as *mut std::ffi::c_void)
}

fn set<T>(window: isize, what: DWMWINDOWATTRIBUTE, value: &T) -> bool {
    unsafe {
        DwmSetWindowAttribute(
            handle(window),
            what,
            std::ptr::from_ref(value).cast(),
            std::mem::size_of::<T>() as u32,
        )
    }
    .is_ok()
}

fn in_dark(window: isize, dark: bool) -> bool {
    set(window, DWMWA_USE_IMMERSIVE_DARK_MODE, &BOOL::from(dark))
}

fn backed(window: isize, material: DWM_SYSTEMBACKDROP_TYPE) -> bool {
    set(window, DWMWA_SYSTEMBACKDROP_TYPE, &material)
}

fn framed(window: isize, margins: &MARGINS) -> bool {
    unsafe { DwmExtendFrameIntoClientArea(handle(window), margins) }.is_ok()
}

// over an extended frame the system draws the close button of any window that keeps its system menu
fn without_system_menu(window: isize) {
    let hwnd = handle(window);
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
    let without = style & !(WS_SYSMENU.0 as isize);
    if style == without {
        return;
    }
    unsafe { SetWindowLongPtrW(hwnd, GWL_STYLE, without) };
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

#[cfg(test)]
#[path = "backdrop_test.rs"]
mod tests;
