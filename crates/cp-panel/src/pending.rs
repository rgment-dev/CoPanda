use crate::Panel;
use cp_core::paste::SETTLE;
use slint::ComponentHandle;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

type Order = Box<dyn FnOnce()>;

thread_local! {
    static PASTES: Cell<usize> = const { Cell::new(0) };
    static ORDERS: RefCell<VecDeque<Order>> = const { RefCell::new(VecDeque::new()) };
}

pub fn begun() {
    PASTES.set(PASTES.get() + 1);
}

pub fn ended(sent: bool) {
    if sent {
        slint::Timer::single_shot(SETTLE, over);
    } else {
        over();
    }
}

fn over() {
    PASTES.set(PASTES.get().saturating_sub(1));
    while PASTES.get() == 0
        && let Some(order) = ORDERS.with_borrow_mut(VecDeque::pop_front)
    {
        order();
    }
}

pub fn once_over(panel: &Panel, order: impl FnOnce(&Panel, bool) + 'static) {
    if PASTES.get() == 0 {
        return order(panel, false);
    }
    let weak = panel.as_weak();
    ORDERS.with_borrow_mut(|orders| {
        orders.push_back(Box::new(move || {
            if let Some(panel) = weak.upgrade() {
                order(&panel, true);
            }
        }));
    });
}

#[cfg(test)]
#[path = "pending_test.rs"]
mod tests;
