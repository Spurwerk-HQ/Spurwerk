// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the keys do while the canvas has the focus (design system 14 §6).

use eframe::egui::EventFilter;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Ui;
use glam::DVec2;
use spwk_ui_kit::api::take_key;

/// The keys that would otherwise move the focus away from the canvas.
pub(crate) const HELD_KEYS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
/// How far one press moves the selection, in millimetres.
const NUDGE: f64 = 1.0;
/// How much further it goes with Shift.
const MORE: f64 = 10.0;

/// A direction on the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Whether the object that gets the focus is selected too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    Focus,
    Selection,
}

/// What the user wants with a key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum KeyAction {
    /// Goes to the next object in a direction.
    Go(Direction, Reach),
    /// Moves the selection by a distance in millimetres.
    Nudge(DVec2),
    /// Opens the focused object in the inspector.
    Inspect,
    /// Takes the selection away.
    Remove,
    /// Ends what the user is doing, or selects nothing.
    Cancel,
}

impl Direction {
    const KEYS: [(Key, Self); 4] = [
        (Key::ArrowLeft, Self::Left),
        (Key::ArrowRight, Self::Right),
        (Key::ArrowUp, Self::Up),
        (Key::ArrowDown, Self::Down),
    ];

    /// The step of length 1 in this direction.
    pub(crate) const fn step(self) -> DVec2 {
        match self {
            Self::Left => DVec2::NEG_X,
            Self::Right => DVec2::X,
            Self::Up => DVec2::Y,
            Self::Down => DVec2::NEG_Y,
        }
    }

    /// Whether `way` lies in the quarter around this direction.
    pub(crate) fn leads(self, way: DVec2) -> bool {
        let ahead = way.dot(self.step());
        ahead > 0.0 && way.perp_dot(self.step()).abs() <= ahead
    }
}

/// Takes the key press that the canvas acts on in this frame.
pub(crate) fn read(ui: &Ui) -> Option<KeyAction> {
    const ALT_SHIFT: Modifiers = Modifiers::ALT.plus(Modifiers::SHIFT);
    for (key, direction) in Direction::KEYS {
        let nudge = direction.step() * NUDGE;
        let actions = [
            (Modifiers::NONE, KeyAction::Go(direction, Reach::Focus)),
            (Modifiers::SHIFT, KeyAction::Go(direction, Reach::Selection)),
            (Modifiers::ALT, KeyAction::Nudge(nudge)),
            (ALT_SHIFT, KeyAction::Nudge(nudge * MORE)),
        ];
        let mut actions = actions.into_iter();
        if let Some((_, action)) = actions.find(|(held, _)| take_key(ui, *held, key)) {
            return Some(action);
        }
    }
    if take_key(ui, Modifiers::NONE, Key::Enter) {
        return Some(KeyAction::Inspect);
    }
    let removes = [Key::Delete, Key::Backspace];
    if removes
        .iter()
        .any(|key| take_key(ui, Modifiers::NONE, *key))
    {
        return Some(KeyAction::Remove);
    }
    take_key(ui, Modifiers::NONE, Key::Escape).then_some(KeyAction::Cancel)
}
