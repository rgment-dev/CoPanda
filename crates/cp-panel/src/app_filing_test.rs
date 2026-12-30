use super::forms::saved;
use super::*;
use crate::app::tests::{Bench, bench_of, id_at, tick, written};
use crate::filing::Kept;
use crate::handing::Refused;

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
    assert_eq!(bench.panel.get_count_text(), Refused::Unfiled.said());
    assert_eq!(uses(&bench, id), 0);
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
