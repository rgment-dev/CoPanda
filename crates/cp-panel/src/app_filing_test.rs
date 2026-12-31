use super::forms::saved;
use super::*;
use crate::app::tests::{Bench, bench_of, id_at, tick, written};
use crate::filing::Kept;

fn put_away() -> (Bench, i64) {
    let bench = bench_of(2, false, |at| format!("clip {at}"));
    let id = i64::from(id_at(&bench.panel, 0));
    bench.panel.hide().expect("the panel hides");
    (bench, id)
}

fn answered(bench: &Bench, id: i64, kept: Kept) {
    saved(&bench.panel, &bench.app.state, id, 0, kept);
    tick(300);
}

fn uses(bench: &Bench, id: i64) -> i64 {
    written(bench);
    let store = bench.app.state.borrow().store.clone();
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("listed");
    let row = page.rows.iter().find(|row| row.id == id).expect("the clip");
    row.paste_count
}

#[test]
fn a_file_that_could_not_be_saved_brings_the_panel_back_with_the_complaint() {
    let (bench, id) = put_away();
    answered(&bench, id, Kept::Failed);
    assert!(bench.panel.window().is_visible());
    assert!(bench.panel.get_complaining());
    assert_eq!(
        Some(bench.panel.get_count_text().as_str()),
        Kept::Failed.complaint().as_deref()
    );
    assert_eq!(uses(&bench, id), 0);
}

#[test]
fn the_panel_says_where_a_rescued_copy_is_for_long_enough_to_read_it() {
    let (bench, id) = put_away();
    let copy = std::path::Path::new("rescued").join("nota.txt");
    answered(&bench, id, Kept::Damaged(Some(copy)));
    tick(7_000);
    assert!(bench.panel.get_complaining());
    tick(1_500);
    assert!(!bench.panel.get_complaining());
}

#[test]
fn a_save_that_was_cancelled_stays_quiet_and_counts_no_use() {
    let (bench, id) = put_away();
    answered(&bench, id, Kept::Cancelled);
    assert!(!bench.panel.window().is_visible());
    assert!(!bench.panel.get_complaining());
    assert_eq!(uses(&bench, id), 0);
}

#[test]
fn a_saved_file_counts_as_a_use_and_leaves_the_panel_away() {
    let (bench, id) = put_away();
    answered(&bench, id, Kept::Saved);
    assert!(!bench.panel.window().is_visible());
    assert!(!bench.panel.get_complaining());
    assert_eq!(uses(&bench, id), 1);
}

#[test]
fn an_answer_for_a_card_deleted_meanwhile_is_taken_in_quietly() {
    let (bench, id) = put_away();
    let store = bench.app.state.borrow().store.clone();
    store.mark_deleted(id, 9).expect("deleted");
    answered(&bench, id, Kept::Saved);
    written(&bench);
    assert!(!bench.panel.window().is_visible());
    assert!(!bench.panel.get_complaining());
}

#[test]
fn an_answer_that_comes_with_the_panel_open_again_leaves_it_open_and_aimed() {
    let (bench, id) = put_away();
    bench.panel.show().expect("the panel shows");
    let ahead = bench.app.state.borrow().ahead.clone();
    ahead.store(7, Ordering::Relaxed);
    for kept in [Kept::Cancelled, Kept::Saved, Kept::Damaged(None)] {
        saved(&bench.panel, &bench.app.state, id, 42, kept.clone());
        assert!(bench.panel.window().is_visible(), "{kept:?}");
        assert_eq!(ahead.load(Ordering::Relaxed), 7, "{kept:?}");
    }
    assert_eq!(
        Some(bench.panel.get_count_text().as_str()),
        Kept::Damaged(None).complaint().as_deref()
    );
}
