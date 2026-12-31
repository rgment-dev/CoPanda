use super::*;

#[test]
fn off_the_main_thread_no_panel_wears_glass() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert!(!wear_glass(NonNull::dangling(), true));
    assert!(!take_off_glass(NonNull::dangling()));
}

#[test]
fn off_the_main_thread_the_probe_has_nothing_to_say() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert_eq!(a_panel_would_wear_glass(8.0), None);
}
