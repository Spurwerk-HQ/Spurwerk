// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a component remembers from one pass to the next while it is on the screen.

use eframe::egui::Context;
use eframe::egui::Id;

#[derive(Clone)]
struct Kept<T> {
    pass: u64,
    value: T,
}

/// Takes what the component `id` kept in the pass before this one.
///
/// Nothing is left of a component that was not shown in the meantime.
pub(crate) fn take<T: Clone + Send + Sync + 'static>(context: &Context, id: Id) -> Option<T> {
    let kept: Option<Kept<T>> = context.data_mut(|data| {
        let kept = data.get_temp(id);
        data.remove::<Kept<T>>(id);
        kept
    });
    let pass = context.cumulative_pass_nr();
    kept.filter(|kept| kept.pass + 1 >= pass)
        .map(|kept| kept.value)
}

/// What the component `id` kept in this pass or in the one before it.
pub(crate) fn look_up<T: Clone + Send + Sync + 'static>(context: &Context, id: Id) -> Option<T> {
    let kept: Option<Kept<T>> = context.data(|data| data.get_temp(id));
    let pass = context.cumulative_pass_nr();
    kept.filter(|kept| kept.pass + 1 >= pass)
        .map(|kept| kept.value)
}

/// Keeps `value` for the next pass.
pub(crate) fn keep<T: Clone + Send + Sync + 'static>(context: &Context, id: Id, value: T) {
    let pass = context.cumulative_pass_nr();
    context.data_mut(|data| data.insert_temp(id, Kept { pass, value }));
}
