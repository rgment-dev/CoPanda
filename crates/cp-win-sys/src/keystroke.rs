use std::ops::RangeInclusive;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    MAP_VIRTUAL_KEY_TYPE, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_INSERT,
    VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SHIFT,
};

pub const OURS: usize = 0x0C0B_9A57;

const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(b'V' as u16);

const VK_UNASSIGNED: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

pub fn mask_batch() -> Vec<INPUT> {
    vec![key(VK_UNASSIGNED, false), key(VK_UNASSIGNED, true)]
}

const MENU_OPENERS: [VIRTUAL_KEY; 3] = [VK_MENU, VK_LWIN, VK_RWIN];

const MODIFIERS: [VIRTUAL_KEY; 5] = [VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_CONTROL];

const SIDED: [VIRTUAL_KEY; 6] = [
    VK_LSHIFT,
    VK_RSHIFT,
    VK_LCONTROL,
    VK_RCONTROL,
    VK_LMENU,
    VK_RMENU,
];

// below are the buttons of the mouse, and above, codes that write nothing
const KEYS: RangeInclusive<u16> = 0x08..=0xE6;

const LOCKS: [u16; 3] = [0x14, 0x90, 0x91];
const F13_TO_F24: RangeInclusive<u16> = 0x7C..=0x87;
const MEDIA: RangeInclusive<u16> = 0xA6..=0xB7;

const EXTENDED: [VIRTUAL_KEY; 1] = [VK_INSERT];

const SHIFT_INSERT_ONLY: [&str; 1] = ["mintty"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chord {
    ControlV,
    ShiftInsert,
}

impl Chord {
    fn keys(self) -> (VIRTUAL_KEY, VIRTUAL_KEY) {
        match self {
            Self::ControlV => (VK_CONTROL, VK_V),
            Self::ShiftInsert => (VK_SHIFT, VK_INSERT),
        }
    }
}

pub fn chord_for(class: Option<&str>) -> Chord {
    match class {
        Some(class)
            if SHIFT_INSERT_ONLY
                .iter()
                .any(|family| of_family(class, family)) =>
        {
            Chord::ShiftInsert
        }
        _ => Chord::ControlV,
    }
}

fn of_family(class: &str, family: &str) -> bool {
    let Some(rest) = class.strip_prefix(family) else {
        return false;
    };
    rest.is_empty()
        || rest
            .strip_prefix('_')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

pub fn menu_opener_held() -> bool {
    MENU_OPENERS.into_iter().any(pressed)
}

pub fn mask_menu() -> bool {
    if !menu_opener_held() {
        return true;
    }
    send(&mask_batch())
}

pub fn paste_batch(chord: Chord) -> Vec<INPUT> {
    paste_batch_with(chord, pressed)
}

fn paste_batch_with(chord: Chord, held: impl Fn(VIRTUAL_KEY) -> bool) -> Vec<INPUT> {
    let down: Vec<VIRTUAL_KEY> = MODIFIERS.into_iter().filter(|code| held(*code)).collect();
    let mut batch = Vec::with_capacity(11);
    if down.iter().any(|code| MENU_OPENERS.contains(code)) {
        batch.extend(mask_batch());
    }
    for code in down {
        batch.push(key(code, true));
    }
    let (modifier, trigger) = chord.keys();
    batch.push(key(modifier, false));
    batch.push(key(trigger, false));
    batch.push(key(trigger, true));
    batch.push(key(modifier, true));
    batch
}

fn key(code: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if EXTENDED.contains(&code) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }

    let scan = unsafe { MapVirtualKeyW(u32::from(code.0), MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: code,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OURS,
            },
        },
    }
}

pub fn send(batch: &[INPUT]) -> bool {
    let sent = unsafe { SendInput(batch, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == batch.len()
}

pub fn modifiers_still_held() -> bool {
    MODIFIERS.into_iter().any(pressed)
}

pub fn keys_down() -> Vec<VIRTUAL_KEY> {
    keys_down_with(pressed)
}

fn keys_down_with(held: impl Fn(VIRTUAL_KEY) -> bool) -> Vec<VIRTUAL_KEY> {
    KEYS.map(VIRTUAL_KEY)
        .filter(|code| !MODIFIERS.contains(code) && !SIDED.contains(code) && !silent(code.0))
        .filter(|code| held(*code))
        .collect()
}

fn silent(code: u16) -> bool {
    LOCKS.contains(&code) || F13_TO_F24.contains(&code) || MEDIA.contains(&code)
}

pub fn still_down(keys: &mut Vec<VIRTUAL_KEY>) -> bool {
    still_down_with(keys, pressed)
}

fn still_down_with(keys: &mut Vec<VIRTUAL_KEY>, held: impl Fn(VIRTUAL_KEY) -> bool) -> bool {
    keys.retain(|code| held(*code));
    !keys.is_empty()
}

fn pressed(code: VIRTUAL_KEY) -> bool {
    let state =
        unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(i32::from(code.0)) };
    state as u16 & 0x8000 != 0
}

#[cfg(test)]
#[path = "keystroke_test.rs"]
mod tests;
