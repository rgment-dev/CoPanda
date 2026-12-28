use super::*;
use std::rc::Rc;
use std::time::Duration;

type Said = Rc<RefCell<Vec<(&'static str, bool)>>>;

fn panel() -> Panel {
    i_slint_backend_testing::init_no_event_loop();
    Panel::new().expect("the panel builds")
}

fn ask(panel: &Panel, said: &Said, order: &'static str) {
    let said = said.clone();
    once_over(panel, move |_, waited| {
        said.borrow_mut().push((order, waited))
    });
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(SETTLE + Duration::from_millis(1));
}

#[test]
fn with_no_paste_on_its_way_an_order_is_obeyed_at_once() {
    let (panel, said) = (panel(), Said::default());
    ask(&panel, &said, "show");
    assert_eq!(*said.borrow(), [("show", false)]);
}

#[test]
fn orders_wait_for_the_paste_and_for_the_target_to_read_it_and_keep_their_order() {
    let (panel, said) = (panel(), Said::default());
    begun();
    ask(&panel, &said, "show");
    ended(true);
    ask(&panel, &said, "forms");
    assert!(said.borrow().is_empty(), "the target has not read it yet");
    settle();
    assert_eq!(*said.borrow(), [("show", true), ("forms", true)]);
    ask(&panel, &said, "plain");
    assert_eq!(said.borrow().last(), Some(&("plain", false)));
}

#[test]
fn a_paste_that_fails_lets_the_orders_go_at_once() {
    let (panel, said) = (panel(), Said::default());
    begun();
    ask(&panel, &said, "show");
    ended(false);
    assert_eq!(*said.borrow(), [("show", true)]);
}

#[test]
fn an_order_that_pastes_holds_back_the_ones_behind_it() {
    let (panel, said) = (panel(), Said::default());
    begun();
    let pasting = said.clone();
    once_over(&panel, move |_, waited| {
        pasting.borrow_mut().push(("plain", waited));
        begun();
    });
    ask(&panel, &said, "show");
    ended(false);
    assert_eq!(*said.borrow(), [("plain", true)]);
    ended(false);
    assert_eq!(*said.borrow(), [("plain", true), ("show", true)]);
}

#[test]
fn with_two_pastes_on_their_way_the_orders_wait_for_both() {
    let (panel, said) = (panel(), Said::default());
    begun();
    begun();
    ask(&panel, &said, "show");
    ended(true);
    settle();
    assert!(said.borrow().is_empty());
    ended(true);
    settle();
    assert_eq!(*said.borrow(), [("show", true)]);
}

#[test]
fn a_paste_holds_orders_back_until_it_has_told_how_it_ended_and_no_longer() {
    let (panel, said) = (panel(), Said::default());
    let (asking, telling) = (panel.clone_strong(), said.clone());
    crate::here::paste_into(
        0,
        || {},
        move |_| {
            ask(&asking, &telling, "show");
            assert!(telling.borrow().is_empty());
        },
    );
    ask(&panel, &said, "forms");
    assert_eq!(*said.borrow(), [("show", true), ("forms", false)]);
}
