use std::ffi::c_void;

type CGEventSourceRef = *const c_void;
type CGEventRef = *const c_void;

unsafe extern "C" {
    fn CGEventSourceCreate(state_id: i32) -> CGEventSourceRef;
    fn CGEventSourceFlagsState(state_id: i32) -> u64;
    fn CGEventSourceKeyState(state_id: i32, keycode: u16) -> bool;
    fn CGEventSourceSetLocalEventsFilterDuringSuppressionState(
        source: CGEventSourceRef,
        filter: u32,
        state: i32,
    );
    fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        keycode: u16,
        key_down: bool,
    ) -> CGEventRef;
    fn CGEventSetFlags(event: CGEventRef, flags: u64);
    fn CGEventPost(tap: u32, event: CGEventRef);
    fn CFRelease(item: *const c_void);
}

const COMBINED_SESSION: i32 = 0;
const HID_TAP: u32 = 0;
const MASK_COMMAND: u64 = 0x0010_0000;
const LEFT_COMMAND: u64 = 0x0000_0008;
const PERMIT_ALL: u32 = 3;
const SUPPRESSION_INTERVAL: i32 = 0;
const KEYCODES: std::ops::RangeInclusive<u16> = 0..=127;
const MODIFIERS: std::ops::RangeInclusive<u16> = 54..=63;
const F13_TO_F20: [u16; 8] = [105, 107, 113, 106, 64, 79, 80, 90];

pub fn physical_modifiers() -> u64 {
    unsafe { CGEventSourceFlagsState(COMBINED_SESSION) }
}

pub fn modifiers_still_held() -> bool {
    const ANY: u64 = 0x000e_0000;
    physical_modifiers() & ANY != 0
}

pub fn keys_down() -> Vec<u16> {
    keys_down_with(pressed)
}

fn keys_down_with(held: impl Fn(u16) -> bool) -> Vec<u16> {
    KEYCODES
        .filter(|code| !MODIFIERS.contains(code) && !F13_TO_F20.contains(code))
        .filter(|code| held(*code))
        .collect()
}

pub fn still_down(keys: &mut Vec<u16>) -> bool {
    still_down_with(keys, pressed)
}

fn still_down_with(keys: &mut Vec<u16>, held: impl Fn(u16) -> bool) -> bool {
    keys.retain(|code| held(*code));
    !keys.is_empty()
}

fn pressed(code: u16) -> bool {
    unsafe { CGEventSourceKeyState(COMBINED_SESSION, code) }
}

pub struct Keystroke {
    source: CGEventSourceRef,
}

impl Keystroke {
    pub fn new() -> Option<Self> {
        let source = unsafe { CGEventSourceCreate(COMBINED_SESSION) };
        if source.is_null() {
            return None;
        }

        unsafe {
            CGEventSourceSetLocalEventsFilterDuringSuppressionState(
                source,
                PERMIT_ALL,
                SUPPRESSION_INTERVAL,
            )
        };
        Some(Self { source })
    }

    pub fn command(&self, keycode: u16) -> bool {
        let flags = MASK_COMMAND | LEFT_COMMAND;
        let (Some(down), Some(up)) = (
            self.event(keycode, true, flags),
            self.event(keycode, false, flags),
        ) else {
            return false;
        };

        unsafe { CGEventPost(HID_TAP, down) };

        unsafe { CFRelease(down) };

        std::thread::sleep(std::time::Duration::from_millis(9));

        unsafe { CGEventPost(HID_TAP, up) };

        unsafe { CFRelease(up) };
        true
    }

    fn event(&self, keycode: u16, down: bool, flags: u64) -> Option<CGEventRef> {
        let event = unsafe { CGEventCreateKeyboardEvent(self.source, keycode, down) };
        if event.is_null() {
            return None;
        }

        unsafe { CGEventSetFlags(event, flags) };
        Some(event)
    }
}

impl Drop for Keystroke {
    fn drop(&mut self) {
        unsafe { CFRelease(self.source) };
    }
}

#[cfg(test)]
#[path = "keystroke_test.rs"]
mod tests;
