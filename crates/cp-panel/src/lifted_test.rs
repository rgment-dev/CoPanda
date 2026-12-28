use super::*;
use crate::tests::{Bench, bench};
use slint::ComponentHandle;
use slint::platform::WindowEvent as Sent;
use std::cell::RefCell;
use std::rc::Rc;

const CONTROL_ALT: ModifiersState = ModifiersState::CONTROL.union(ModifiersState::ALT);

#[test]
fn a_modifier_told_on_arrival_that_nobody_holds_is_let_go_with_the_next_key() {
    let mut lifted = Lifted::default();
    lifted.learn(Heard::Told(ModifiersState::CONTROL));
    assert_eq!(lifted.learn(Heard::Pressed), ModifiersState::CONTROL);
    assert_eq!(
        lifted.learn(Heard::Pressed),
        ModifiersState::empty(),
        "it is let go once"
    );
}

#[test]
fn a_modifier_still_held_stays() {
    let mut lifted = Lifted::default();
    lifted.learn(Heard::Told(ModifiersState::CONTROL));
    lifted.learn(Heard::Told(ModifiersState::ALT));
    lifted.learn(Heard::Held(CONTROL_ALT));
    assert_eq!(lifted.learn(Heard::Pressed), ModifiersState::empty());
}

#[test]
fn of_two_told_only_the_one_nobody_holds_is_let_go() {
    let mut lifted = Lifted::default();
    lifted.learn(Heard::Told(ModifiersState::CONTROL));
    lifted.learn(Heard::Told(ModifiersState::ALT));
    lifted.learn(Heard::Held(ModifiersState::ALT));
    assert_eq!(lifted.learn(Heard::Pressed), ModifiersState::CONTROL);
}

#[test]
fn a_key_pressed_with_nothing_told_lets_nothing_go() {
    let mut lifted = Lifted::default();
    lifted.learn(Heard::Held(ModifiersState::CONTROL));
    assert_eq!(lifted.learn(Heard::Pressed), ModifiersState::empty());
}

#[test]
fn only_the_modifiers_are_told_on_arrival() {
    for (key, one) in [
        (NamedKey::Control, ModifiersState::CONTROL),
        (NamedKey::Alt, ModifiersState::ALT),
        (NamedKey::Shift, ModifiersState::SHIFT),
        (NamedKey::Super, ModifiersState::SUPER),
    ] {
        assert_eq!(modifier_of(&Key::Named(key)), Some(one), "{key:?}");
    }
    assert_eq!(modifier_of(&Key::Named(NamedKey::Enter)), None);
    assert_eq!(modifier_of(&Key::Character("v".into())), None);
}

type Asked = Rc<RefCell<Vec<&'static str>>>;

fn listening() -> (Bench, Asked) {
    let bench = bench(3);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    let asked = Asked::default();
    let (pasted, chosen) = (asked.clone(), asked.clone());
    bench
        .panel
        .on_paste(move |_| pasted.borrow_mut().push("paste"));
    bench
        .panel
        .on_ask_forms(move |_| chosen.borrow_mut().push("forms"));
    (bench, asked)
}

fn send_down(bench: &Bench, key: Said) {
    bench
        .panel
        .window()
        .dispatch_event(Sent::KeyPressed { text: key.into() });
}

#[test]
fn return_pastes_once_a_stuck_modifier_is_let_go() {
    for (key, stuck) in [
        (Said::Control, ModifiersState::CONTROL),
        (Said::ControlR, ModifiersState::CONTROL),
        (Said::Alt, ModifiersState::ALT),
    ] {
        let (bench, asked) = listening();
        send_down(&bench, key);
        let_go(bench.panel.window(), stuck);
        send_down(&bench, Said::Return);
        assert_eq!(*asked.borrow(), ["paste"]);
    }
}

#[test]
fn return_with_a_modifier_held_still_asks_for_the_forms() {
    let (bench, asked) = listening();
    send_down(&bench, Said::Control);
    let_go(bench.panel.window(), ModifiersState::empty());
    send_down(&bench, Said::Return);
    assert_eq!(*asked.borrow(), ["forms"]);
}

#[test]
fn a_click_and_the_wheel_count_as_a_key_and_moving_the_pointer_does_not() {
    use i_slint_backend_winit::winit::event::{
        DeviceId, MouseButton, MouseScrollDelta, TouchPhase,
    };
    let device_id = DeviceId::dummy();
    let click = |state| WindowEvent::MouseInput {
        device_id,
        state,
        button: MouseButton::Left,
    };
    let wheel = WindowEvent::MouseWheel {
        device_id,
        delta: MouseScrollDelta::LineDelta(0.0, -1.0),
        phase: TouchPhase::Moved,
    };
    let left = WindowEvent::CursorLeft { device_id };
    assert_eq!(
        heard_in(&click(ElementState::Pressed)),
        Some(Heard::Pressed)
    );
    assert_eq!(heard_in(&wheel), Some(Heard::Pressed));
    assert_eq!(heard_in(&click(ElementState::Released)), None);
    assert_eq!(heard_in(&left), None);
    let held = WindowEvent::ModifiersChanged(CONTROL_ALT.into());
    assert_eq!(heard_in(&held), Some(Heard::Held(CONTROL_ALT)));
}
