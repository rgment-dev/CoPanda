use super::*;

const V: u16 = 9;
const RETURN: u16 = 36;
const SHIFT: u16 = 56;
const CONTROL: u16 = 59;

#[test]
fn whatever_key_the_shortcut_ends_in_is_noted_and_its_modifiers_are_not() {
    let shortcut = [CONTROL, SHIFT, V];
    assert_eq!(keys_down_with(|code| shortcut.contains(&code)), [V]);
}

#[test]
fn no_modifier_is_a_key_to_wait_for() {
    let noted = keys_down_with(|_| true);
    assert!(noted.contains(&RETURN));
    assert!(noted.iter().all(|code| !MODIFIERS.contains(code)));
}

#[test]
fn a_noted_key_pressed_again_after_it_came_up_does_not_count() {
    let mut keys = vec![V, RETURN];
    assert!(still_down_with(&mut keys, |code| code == RETURN));
    assert_eq!(keys, [RETURN]);
    assert!(!still_down_with(&mut keys, |code| code == V));
}

#[test]
fn a_key_that_types_nothing_is_not_waited_for() {
    let noted = keys_down_with(|_| true);
    assert!(F13_TO_F20.iter().all(|code| !noted.contains(code)));
}
