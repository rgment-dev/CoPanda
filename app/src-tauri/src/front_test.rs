use super::open_besides;

#[test]
fn a_window_in_sight_keeps_the_app_in_front() {
    assert!(open_besides([("main", true)], &[]));
    assert!(open_besides([("welcome", false), ("main", true)], &[]));
}

#[test]
fn with_no_window_in_sight_the_app_gives_way() {
    assert!(!open_besides([], &[]));
    assert!(!open_besides([("main", false)], &[]));
}

#[test]
fn a_window_on_its_way_out_does_not_count() {
    let leaving = ["welcome", "ready"];
    assert!(!open_besides(
        [("welcome", true), ("ready", true)],
        &leaving
    ));
    assert!(open_besides([("welcome", true), ("main", true)], &leaving));
}
