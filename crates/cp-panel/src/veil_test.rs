use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Told = Rc<RefCell<Vec<bool>>>;

fn window(takes_it: bool) -> (Told, impl Fn(bool) -> bool + 'static) {
    i_slint_backend_testing::init_no_event_loop();
    let told = Told::default();
    let kept = told.clone();
    (told, move |cloaked| {
        kept.borrow_mut().push(cloaked);
        takes_it
    })
}

fn after(wait: Duration) {
    i_slint_backend_testing::mock_elapsed_time(wait);
}

#[test]
fn the_window_is_uncovered_once_its_drawing_is_over_and_not_before() {
    let veil = Veil::default();
    let (told, cloak) = window(true);
    veil.fall(cloak);
    after(Duration::from_millis(100));
    veil.drawing();
    assert_eq!(*told.borrow(), [true]);
    after(Duration::from_millis(1));
    assert_eq!(*told.borrow(), [true, false]);
    veil.drawing();
    after(DRAWN_AT_MOST_IN);
    assert_eq!(*told.borrow(), [true, false]);
}

#[test]
fn a_window_that_never_draws_is_uncovered_all_the_same() {
    let veil = Veil::default();
    let (told, cloak) = window(true);
    veil.fall(cloak);
    after(DRAWN_AT_MOST_IN);
    assert_eq!(*told.borrow(), [true, false]);
}

#[test]
fn a_window_opened_again_before_it_drew_is_uncovered_by_its_own_drawing() {
    let veil = Veil::default();
    let (told, cloak) = window(true);
    let cloak = Rc::new(cloak);
    let again = cloak.clone();
    veil.fall(move |cloaked| cloak(cloaked));
    after(DRAWN_AT_MOST_IN / 2);
    veil.fall(move |cloaked| again(cloaked));
    after(DRAWN_AT_MOST_IN / 2);
    assert_eq!(*told.borrow(), [true, true]);
    veil.drawing();
    after(Duration::from_millis(1));
    assert_eq!(*told.borrow(), [true, true, false]);
}

#[test]
fn a_window_that_could_not_be_covered_is_left_alone() {
    let veil = Veil::default();
    let (told, cloak) = window(false);
    veil.fall(cloak);
    after(DRAWN_AT_MOST_IN);
    assert_eq!(*told.borrow(), [true]);
}
