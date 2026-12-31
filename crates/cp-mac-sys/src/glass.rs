use crate::bubble::{corner_of, rounded, window_of};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua,
    NSAppearanceNameDarkAqua, NSBackingStoreType, NSColor, NSGlassEffectView,
    NSGlassEffectViewStyle, NSResponder, NSScreen, NSTitlebarSeparatorStyle, NSView,
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
    NSWindow, NSWindowAnimationBehavior, NSWindowDidResizeNotification, NSWindowOrderingMode,
    NSWindowStyleMask, NSWindowTitleVisibility, NSWorkspace,
};
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSNotificationCenter, NSObject, NSPoint, NSRect, NSSize,
};
use std::ffi::c_void;
use std::ptr::NonNull;

define_class!(
    #[unsafe(super(NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CopyPasteGlass"]
    struct Glass;

    impl Glass {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            false
        }

        #[unsafe(method(constrainFrameRect:toScreen:))]
        fn stays_with_the_panel(&self, wanted: NSRect, _screen: Option<&NSScreen>) -> NSRect {
            wanted
        }

        #[unsafe(method(panelResized:))]
        fn panel_resized(&self, _said: &NSNotification) {
            if let Some(panel) = self.parentWindow() {
                cover(&panel, self);
            }
        }
    }
);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glazed {
    pub right_behind: bool,
    pub refuses_the_keys: bool,
    pub lets_clicks_through: bool,
    pub casts_the_only_shadow: bool,
    pub silent_to_a_reader: bool,
    pub follows_a_move: bool,
    pub follows_a_resize: bool,
    pub takes_the_corner: bool,
    pub turns_light: bool,
    pub worn_once: bool,
    pub hides_with_the_panel: bool,
    pub comes_off: bool,
    pub gives_the_shadow_back: bool,
}

pub fn glass_is_worn_here() -> bool {
    !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

pub fn round_the_panel(ns_view: NonNull<c_void>, corner: f64, edge: [f64; 4]) -> bool {
    window_of(ns_view).is_some_and(|panel| round(&panel, corner) && edged(&panel, edge))
}

pub fn wear_glass(ns_view: NonNull<c_void>, dark: bool) -> bool {
    let (Some(mtm), Some(panel)) = (MainThreadMarker::new(), window_of(ns_view)) else {
        return false;
    };
    wear(mtm, &panel, dark)
}

pub fn take_off_glass(ns_view: NonNull<c_void>) -> bool {
    window_of(ns_view).is_some_and(|panel| take_off(&panel))
}

fn round(panel: &NSWindow, corner: f64) -> bool {
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    let done = rounded(panel, corner);
    panel.invalidateShadow();
    done
}

fn edged(panel: &NSWindow, [red, green, blue, alpha]: [f64; 4]) -> bool {
    let Some(layer) = panel.contentView().and_then(|view| layer_of(&view)) else {
        return false;
    };
    let ink = NSColor::colorWithSRGBRed_green_blue_alpha(red, green, blue, alpha).CGColor();
    let () = unsafe { msg_send![&*layer, setBorderColor: &*ink] };
    let () = unsafe { msg_send![&*layer, setBorderWidth: 1.0_f64] };
    true
}

fn layer_of(view: &NSView) -> Option<Retained<AnyObject>> {
    unsafe { msg_send![view, layer] }
}

fn wear(mtm: MainThreadMarker, panel: &NSWindow, dark: bool) -> bool {
    let glass = behind(panel).unwrap_or_else(|| put_behind(mtm, panel));
    let Some(material) = glass.contentView() else {
        return false;
    };
    glass.setLevel(panel.level());
    glass.setCollectionBehavior(panel.collectionBehavior() | crate::floating::REACHES);
    panel.setHasShadow(false);
    cover(panel, &glass);
    toned(&material, dark);
    let corner = corner_of(panel).0.unwrap_or(0.0);
    if let Some(liquid) = liquid(&material) {
        liquid.setCornerRadius(corner);
        return true;
    }
    rounded(&glass, corner)
}

fn take_off(panel: &NSWindow) -> bool {
    let Some(glass) = behind(panel) else {
        return false;
    };
    panel.removeChildWindow(&glass);
    glass.close();
    panel.setHasShadow(true);
    true
}

fn behind(panel: &NSWindow) -> Option<Retained<Glass>> {
    panel
        .childWindows()?
        .iter()
        .find_map(|child| child.downcast::<Glass>().ok())
}

// the system keeps its wide, soft shadow for windows with a title bar
const CASTS_WIDE: NSWindowStyleMask =
    NSWindowStyleMask::Titled.union(NSWindowStyleMask::FullSizeContentView);

fn put_behind(mtm: MainThreadMarker, panel: &NSWindow) -> Retained<Glass> {
    let glass: Retained<Glass> = unsafe {
        msg_send![
            Glass::alloc(mtm),
            initWithContentRect: panel.frame(),
            styleMask: CASTS_WIDE,
            backing: NSBackingStoreType::Buffered,
            defer: false,
        ]
    };
    unsafe { glass.setReleasedWhenClosed(false) };
    glass.setOpaque(false);
    glass.setBackgroundColor(Some(&NSColor::clearColor()));
    glass.setTitlebarAppearsTransparent(true);
    glass.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    glass.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
    glass.setHasShadow(true);
    glass.setIgnoresMouseEvents(true);
    glass.setHidesOnDeactivate(false);
    glass.setAnimationBehavior(NSWindowAnimationBehavior::None);
    glass.setAccessibilityElement(false);
    glass.setAccessibilityHidden(true);
    glass.setContentView(Some(&material(mtm)));
    unsafe { panel.addChildWindow_ordered(&glass, NSWindowOrderingMode::Below) };
    let resized = unsafe { NSWindowDidResizeNotification };
    unsafe {
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            &glass,
            sel!(panelResized:),
            Some(resized),
            Some(panel),
        );
    }
    glass
}

fn material(mtm: MainThreadMarker) -> Retained<NSView> {
    if has_liquid_glass() {
        let liquid = NSGlassEffectView::new(mtm);
        liquid.setStyle(NSGlassEffectViewStyle::Clear);
        return Retained::into_super(liquid);
    }
    let vibrant = NSVisualEffectView::new(mtm);
    vibrant.setMaterial(NSVisualEffectMaterial::HUDWindow);
    vibrant.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    vibrant.setState(NSVisualEffectState::Active);
    Retained::into_super(vibrant)
}

// before macOS 26 the class does not exist, and even a downcast to it panics
fn has_liquid_glass() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some()
}

fn liquid(material: &NSView) -> Option<&NSGlassEffectView> {
    has_liquid_glass()
        .then(|| material.downcast_ref::<NSGlassEffectView>())
        .flatten()
}

fn cover(panel: &NSWindow, glass: &NSWindow) {
    if let Some(content) = panel.contentView() {
        glass.setFrame_display(panel.convertRectToScreen(content.frame()), true);
        glass.invalidateShadow();
    }
}

fn toned(material: &NSView, dark: bool) {
    let name = if dark {
        unsafe { NSAppearanceNameDarkAqua }
    } else {
        unsafe { NSAppearanceNameAqua }
    };
    material.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
}

fn is_dark(material: &NSView) -> bool {
    let dark = unsafe { NSAppearanceNameDarkAqua };
    material
        .appearance()
        .is_some_and(|worn| worn.name().isEqualToString(dark))
}

fn corner_worn(glass: &NSWindow, material: &NSView) -> Option<f64> {
    liquid(material).map_or_else(|| corner_of(glass).0, |liquid| Some(liquid.cornerRadius()))
}

pub fn a_panel_would_wear_glass(corner: f64) -> Option<Glazed> {
    let mtm = MainThreadMarker::new()?;
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::Resizable;
    let panel = crate::bubble::plain(mtm, style);
    round(&panel, corner);
    panel.orderFrontRegardless();
    let dressed = wear(mtm, &panel, true);
    let glass = behind(&panel)?;
    let material = glass.contentView()?;
    let was_dark = is_dark(&material);
    panel.setFrameOrigin(NSPoint::new(30.0, 50.0));
    let follows_a_move = glass.frame() == panel.frame();
    let grown = NSRect::new(NSPoint::new(10.0, 20.0), NSSize::new(60.0, 90.0));
    panel.setFrame_display(grown, false);
    let follows_a_resize = glass.frame() == grown;
    let dressed_again = wear(mtm, &panel, false);
    let children = panel.childWindows().map_or(0, |all| all.len());
    let shown = glass.isVisible();
    panel.orderOut(None);
    let gone = !glass.isVisible();
    panel.orderFrontRegardless();
    let glazed = Glazed {
        right_behind: dressed && shown && glass.level() == panel.level(),
        refuses_the_keys: !glass.canBecomeKeyWindow() && !glass.canBecomeMainWindow(),
        lets_clicks_through: glass.ignoresMouseEvents(),
        casts_the_only_shadow: glass.hasShadow() && !panel.hasShadow(),
        silent_to_a_reader: !glass.isAccessibilityElement() && glass.isAccessibilityHidden(),
        follows_a_move,
        follows_a_resize,
        takes_the_corner: corner_worn(&glass, &material) == Some(corner),
        turns_light: was_dark && !is_dark(&material),
        worn_once: dressed_again && children == 1,
        hides_with_the_panel: gone && glass.isVisible(),
        comes_off: take_off(&panel)
            && behind(&panel).is_none()
            && !glass.isVisible()
            && !take_off(&panel),
        gives_the_shadow_back: panel.hasShadow(),
    };
    panel.orderOut(None);
    panel.close();
    Some(glazed)
}

#[cfg(test)]
#[path = "glass_test.rs"]
mod tests;
