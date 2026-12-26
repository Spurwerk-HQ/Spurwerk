// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user activates in an open dialog, before the window is drawn.

use eframe::egui::AsIdSalt;
use eframe::egui::Context;
use eframe::egui::Id;

use crate::state;

/// Whether the user activates the button of the action at `index` of the open dialog `key` in this
/// frame, in the order in which the dialog got its actions.
///
/// It is known before anything of the frame is drawn, for what must not wait for that. The dialog
/// itself answers later in the same frame.
#[must_use]
pub fn is_action_activated(context: &Context, key: impl AsIdSalt, index: usize) -> bool {
    let place = place(Id::unique(key), index);
    let button: Option<Id> = state::look_up(context, place);
    button
        .and_then(|button| context.read_response(button))
        .is_some_and(|button| button.clicked())
}

/// Remembers `button` as the one of the action at `index` of `dialog`.
pub(super) fn remember(context: &Context, dialog: Id, index: usize, button: Id) {
    state::keep(context, place(dialog, index), button);
}

fn place(dialog: Id, index: usize) -> Id {
    dialog.with(("action-button", index))
}
