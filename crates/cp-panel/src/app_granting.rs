use super::*;
use cp_core::paste::Failure;

pub fn wire(panel: &Panel, state: &Rc<RefCell<State>>) {
    let (ui, state) = (panel.as_weak(), state.clone());
    panel.on_grant_taken(move || {
        if let Some(ui) = ui.upgrade() {
            crate::granting::take(&ui, || step_aside(&ui, &state, Leaving::Away));
        }
    });
    let ui = panel.as_weak();
    panel.on_grant_put_away(move || {
        if let Some(ui) = ui.upgrade() {
            crate::granting::dismiss(&ui);
        }
    });
}

fn aim_again(state: &Rc<RefCell<State>>, ahead: isize) {
    let _ = state
        .borrow()
        .ahead
        .compare_exchange(0, ahead, Ordering::Relaxed, Ordering::Relaxed);
}

pub fn back_in_sight(ui: &Panel, state: &Rc<RefCell<State>>, ahead: isize) -> bool {
    aim_again(state, ahead);
    state.borrow_mut().behind = true;
    crate::veil::fall(ui);
    if ui.show().is_err() {
        return false;
    }
    wear(ui);
    forward(ui);
    appear(ui);
    watch_leaving(ui, state);
    true
}

pub fn unpasted(ui: &Panel, state: &Rc<RefCell<State>>, ahead: isize, why: Failure, going: Going) {
    let said = crate::excuse::why_not(why, crate::say::current());
    note(&format!(
        "it stays on the clipboard, unpasted: {why:?}: {said}"
    ));
    stop_lingering(ui, &state.borrow().lingering);
    state.borrow_mut().behind = true;
    if why.is_permanent() {
        aim_again(state, ahead);
        return tell_aside(ui, state, ahead, said);
    }
    if !back_in_sight(ui, state, ahead) {
        return;
    }
    if !crate::granting::offered(why) {
        return complain(ui, said);
    }
    if going == Going::AtOnce {
        return offer_to_grant(ui);
    }
    // the strip moves the cards, and a double click still owes its second one
    let weak = ui.as_weak();
    let lasts = crate::showing::lingering_for(here::double_click());
    crate::granting::later(lasts, move || {
        if let Some(ui) = weak.upgrade().filter(|ui| ui.window().is_visible()) {
            offer_to_grant(&ui);
        }
    });
}

pub fn stop_telling(ui: &Panel, state: &Rc<RefCell<State>>) {
    let (telling, card) = (
        state.borrow().telling.clone(),
        state.borrow().card.upgrade(),
    );
    if telling.on() {
        telling.stop();
        ui.set_complaining(false);
    }
    if let Some(card) = card {
        card.stop_telling();
    }
}

fn tell_aside(ui: &Panel, state: &Rc<RefCell<State>>, ahead: isize, said: &str) {
    let (weak, held) = (ui.as_weak(), Rc::downgrade(state));
    ui.set_count_text(said.into());
    ui.set_complaining(true);
    state.borrow().leaving.stop();
    state.borrow().telling.start(move || {
        let (Some(ui), Some(state)) = (weak.upgrade(), held.upgrade()) else {
            return;
        };
        ui.set_complaining(false);
        ui.invoke_reopened();
        if !ui.window().is_visible() {
            return;
        }
        if handle_of(ui.window()).is_some_and(here::holds_front) {
            watch_leaving(&ui, &state);
        } else if state.borrow().kept.get().hides {
            vanish(&ui, crate::showing::Gone::Told);
        }
    });
    here::hand_back(ahead);
}

fn offer_to_grant(ui: &Panel) {
    crate::granting::show(ui);
    ui.invoke_reopened();
}
