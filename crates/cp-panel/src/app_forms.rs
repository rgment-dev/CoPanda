use super::*;
use crate::filing::{Kept, Loose};
use crate::forming::{self, Making, Ticket};
use crate::handing::{Asked, Awaited, paste_as_soon, paste_formed};

impl App {
    pub(super) fn wire_forms(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_sheet_cancel(move || {
            if let Some(ui) = ui.upgrade() {
                cancel(&ui, &state);
            }
        });
        let (ui, held) = (self.ui.clone(), Rc::downgrade(&self.state));
        forming::listen(move |id| {
            if let (Some(ui), Some(state)) = (ui.upgrade(), held.upgrade()) {
                renew(&ui, &state, id);
            }
        });
    }
}

pub(super) fn paste_form(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, key: &str) {
    if state.borrow().making.is_some() {
        return;
    }
    let (aimed, towards) = (aimed(state), ahead_of(state));
    let picked = picked_now(state, id);
    let guessing = Rc::downgrade(state);
    let landing = (ui.as_weak(), Rc::downgrade(state));
    let awaited = Awaited {
        guessed: Box::new(move |ms| {
            if let Some(state) = guessing.upgrade()
                && let Some(making) = state.borrow_mut().making.as_mut()
            {
                making.guessed = Some(ms);
            }
        }),
        landed: Box::new(move |made| {
            if let (Some(ui), Some(state)) = (landing.0.upgrade(), landing.1.upgrade()) {
                landed(&ui, &state, made);
            }
        }),
    };
    let asked = paste_as_soon(
        &aimed.store,
        aimed.by(),
        (id, key),
        towards,
        picked.as_deref(),
        awaited,
    );
    answered(ui, state, asked, id, key);
}

fn answered(ui: &Panel, state: &Rc<RefCell<State>>, asked: Asked, id: i64, key: &str) {
    match asked {
        Asked::Aside(ticket) => begin(ui, state, ticket, id, key),
        Asked::Done(Ok(())) => {
            ui.set_sheet_open(false);
            deliver(ui, state, Going::AtOnce);
        }
        Asked::Done(Err(refused)) => {
            ui.set_sheet_open(false);
            complain(ui, refused.said());
        }
        Asked::Where(loose) => save(ui, state, loose),
    }
}

fn save(ui: &Panel, state: &Rc<RefCell<State>>, loose: Loose) {
    let balloon = state.borrow().balloon.clone();
    balloon.put_away_now();
    stop_telling(ui, state);
    ui.set_sheet_open(false);
    let ahead = state.borrow().ahead.swap(0, Ordering::Relaxed);
    crate::showing::hidden(ui, crate::showing::Gone::Saving);
    let _ = ui.hide();
    let (id, weak, held) = (loose.id, ui.as_weak(), Rc::downgrade(state));
    crate::filing::ask(loose, move |kept| {
        if let (Some(ui), Some(state)) = (weak.upgrade(), held.upgrade()) {
            saved(&ui, &state, id, ahead, kept);
        }
    });
}

fn give_back(ui: &Panel, state: &Rc<RefCell<State>>, ahead: isize) {
    let card = state.borrow().card.upgrade();
    if !ui.window().is_visible() && !card.is_some_and(|card| card.on_screen()) {
        here::hand_back(ahead);
    }
}

pub(super) fn saved(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, ahead: isize, kept: Kept) {
    if kept == Kept::Saved {
        let aimed = aimed(state);
        aimed.by().used(&aimed.store, id);
    }
    let Some(said) = kept.complaint() else {
        return give_back(ui, state, ahead);
    };
    if back_in_sight(ui, state, ahead) {
        complain_for(ui, &said, kept.stays());
    }
}

fn begin(ui: &Panel, state: &Rc<RefCell<State>>, ticket: Ticket, id: i64, key: &str) {
    let (weak, held) = (ui.as_weak(), Rc::downgrade(state));
    let making = Making::new(ticket, id, key, move || {
        if let (Some(ui), Some(state)) = (weak.upgrade(), held.upgrade()) {
            tick(&ui, &state);
        }
    });
    ui.set_sheet_cancel_said(crate::say::say(panel::FORM_CANCEL).into());
    ui.set_sheet_making(key.into());
    state.borrow_mut().making = Some(making);
}

fn tick(ui: &Panel, state: &Rc<RefCell<State>>) {
    let look = {
        let held = state.borrow();
        let Some(making) = held.making.as_ref() else {
            return;
        };
        making.look()
    };
    ui.set_sheet_busy(look.busy);
    ui.set_sheet_slow(look.slow);
    ui.set_sheet_progress(look.progress);
    ui.set_sheet_wait(forming::wait_said(look.left).into());
}

fn ended(ui: &Panel, state: &Rc<RefCell<State>>) -> Option<Making> {
    let making = state.borrow_mut().making.take()?;
    making.ticking.stop();
    ui.set_sheet_making(Default::default());
    ui.set_sheet_busy(false);
    ui.set_sheet_slow(false);
    ui.set_sheet_progress(0.0);
    ui.set_sheet_wait(Default::default());
    Some(making)
}

fn cancel(ui: &Panel, state: &Rc<RefCell<State>>) {
    if let Some(making) = ended(ui, state) {
        forming::cancel(making.ticket);
        note("a form that took long to make was given up before it was pasted");
    }
}

fn landed(ui: &Panel, state: &Rc<RefCell<State>>, formed: forming::Formed) {
    let Some(making) = ended(ui, state) else {
        return;
    };
    let still = ui.window().is_visible()
        && ui.get_sheet_open()
        && state.borrow().asking == Asking::Forms(making.id);
    if !still {
        note("a form was made after its menu had gone, so it was not pasted");
        return;
    }
    let aimed = aimed(state);
    let asked = paste_formed(&aimed.store, aimed.by(), making.key.as_str(), formed);
    answered(ui, state, asked, making.id, &making.key);
}

pub(super) fn renew(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    if !ui.get_sheet_open() || state.borrow().asking != Asking::Forms(id) {
        return;
    }
    let picked = picked_now(state, id);
    let rows = {
        let state = state.borrow();
        let undetected = state.kept.get().undetected;
        crate::handing::forms_answered(&state.store, id, picked.as_deref(), undetected)
    };
    if rows.is_empty() {
        return;
    }
    let current = ui
        .get_sheet_rows()
        .row_data(usize::try_from(ui.get_sheet_current()).unwrap_or(0))
        .map(|row| row.key);
    forming::renew_rows(&ui.get_sheet_rows(), rows.clone()).unwrap_or_else(|| {
        let at = current
            .and_then(|key| rows.iter().position(|row| row.key == key))
            .unwrap_or(0);
        ui.set_sheet_rows(ModelRc::from(Rc::new(slint::VecModel::from(rows))));
        ui.set_sheet_current(i32::try_from(at).unwrap_or(0));
    });
}
