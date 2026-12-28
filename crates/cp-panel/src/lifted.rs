use i_slint_backend_winit::winit::event::{ElementState, WindowEvent};
use i_slint_backend_winit::winit::keyboard::{Key, ModifiersState, NamedKey};
use slint::platform::Key as Said;

// Windows can tell a window that takes the keys of a modifier already let go, and never of its release
#[derive(Default)]
pub struct Lifted {
    told: ModifiersState,
    held: ModifiersState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heard {
    Told(ModifiersState),
    Held(ModifiersState),
    Pressed,
}

impl Lifted {
    pub fn hear(&mut self, window: &slint::Window, event: &WindowEvent) {
        if let Some(heard) = heard_in(event) {
            let_go(window, self.learn(heard));
        }
    }

    fn learn(&mut self, heard: Heard) -> ModifiersState {
        match heard {
            Heard::Told(one) => self.told |= one,
            Heard::Held(now) => self.held = now,
            Heard::Pressed => return std::mem::take(&mut self.told) - self.held,
        }
        ModifiersState::empty()
    }
}

fn heard_in(event: &WindowEvent) -> Option<Heard> {
    match event {
        WindowEvent::KeyboardInput {
            event,
            is_synthetic,
            ..
        } if event.state.is_pressed() => {
            if *is_synthetic {
                modifier_of(&event.logical_key).map(Heard::Told)
            } else {
                Some(Heard::Pressed)
            }
        }
        WindowEvent::ModifiersChanged(now) => Some(Heard::Held(now.state())),
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        }
        | WindowEvent::MouseWheel { .. } => Some(Heard::Pressed),
        _ => None,
    }
}

fn modifier_of(key: &Key) -> Option<ModifiersState> {
    match key {
        Key::Named(NamedKey::Control) => Some(ModifiersState::CONTROL),
        Key::Named(NamedKey::Alt) => Some(ModifiersState::ALT),
        Key::Named(NamedKey::Shift) => Some(ModifiersState::SHIFT),
        Key::Named(NamedKey::Super) => Some(ModifiersState::SUPER),
        _ => None,
    }
}

fn let_go(window: &slint::Window, stuck: ModifiersState) {
    for (one, keys) in [
        (
            ModifiersState::CONTROL,
            [Said::Control, Said::ControlR].as_slice(),
        ),
        (ModifiersState::ALT, &[Said::Alt]),
        (ModifiersState::SHIFT, &[Said::Shift, Said::ShiftR]),
        (ModifiersState::SUPER, &[Said::Meta, Said::MetaR]),
    ] {
        if !stuck.contains(one) {
            continue;
        }
        for key in keys {
            window.dispatch_event(slint::platform::WindowEvent::KeyReleased {
                text: (*key).into(),
            });
        }
    }
}

#[cfg(test)]
#[path = "lifted_test.rs"]
mod tests;
