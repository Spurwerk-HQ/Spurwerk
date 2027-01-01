// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The reserved place of the safety controls (design system 16 §2).

use eframe::egui::Align;
use eframe::egui::Align2;
use eframe::egui::Area;
use eframe::egui::AreaState;
use eframe::egui::Id;
use eframe::egui::Layout;
use eframe::egui::Order;
use eframe::egui::Rect;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;
use crate::state;

/// How the two safety controls lie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SafetyPlaces {
    /// Beside each other.
    #[default]
    Beside,
    /// The second one below the first, for a window without room beside it.
    Below,
}

/// Interior spacing of a safety control, independent of the distance between targets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Insets {
    pub(crate) padding: f32,
    pub(crate) gap: f32,
}

impl Insets {
    pub(crate) fn regular(kit: &Kit) -> Self {
        Self {
            padding: kit.length(LengthToken::Space3),
            gap: kit.length(LengthToken::Space2),
        }
    }

    pub(crate) fn compact(kit: &Kit) -> Self {
        let inset = kit.length(LengthToken::Space1);
        Self {
            padding: inset,
            gap: inset,
        }
    }
}

/// The distance between two safety controls beside each other.
#[must_use]
pub fn safety_gap(kit: &Kit) -> f32 {
    kit.length(LengthToken::Space4)
}

/// Adds the row of the safety controls to `ui` and draws the two that `controls` adds at its
/// trailing end, above every dialog, menu and tooltip of the window.
///
/// A window has one such row.
pub fn show_safety_row<T>(
    ui: &mut Ui,
    kit: &Kit,
    places: SafetyPlaces,
    controls: impl FnOnce(&mut Ui) -> T,
) -> T {
    let margin = kit.length(LengthToken::Space1);
    let control = kit.length(LengthToken::SizeSafetyMin);
    let gap_below = kit.length(LengthToken::Space2);
    let (height, layout) = match places {
        SafetyPlaces::Beside => (control, Layout::left_to_right(Align::Center)),
        SafetyPlaces::Below => (2.0 * control + gap_below, Layout::top_down(Align::Max)),
    };
    let width = ui.available_width();
    let (_, row) = ui.allocate_space(vec2(width, height + 2.0 * margin));
    let id = Id::unique(("safety-row", ui.viewport_id()));
    let size = |ui: &Ui| AreaState::load(ui.ctx(), id).and_then(|area| area.size);
    let last_size = size(ui);
    let shown = Area::new(id)
        .order(Order::TOP)
        .movable(false)
        .constrain(false)
        .fade_in(false)
        .pivot(Align2::RIGHT_CENTER)
        .fixed_pos(row.right_center())
        .show(ui, |ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing = vec2(safety_gap(kit), gap_below);
            let controls = ui.with_layout(layout, controls);
            occupy(ui, Occupant::Controls, controls.response.rect);
            controls.inner
        });
    if size(ui) != last_size {
        // The area is aligned by the size that it had in the last frame.
        ui.ctx().request_repaint();
    }
    shown.inner
}

/// What stands above every dialog of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Occupant {
    /// The two safety controls.
    Controls,
    /// The band that reports the emergency stop.
    Band,
}

impl Occupant {
    fn id(self, ui: &Ui) -> Id {
        Id::unique(("above-dialogs", self, ui.viewport_id()))
    }
}

/// Tells the dialogs of the window that `occupant` stands at `rect`.
pub(crate) fn occupy(ui: &Ui, occupant: Occupant, rect: Rect) {
    state::keep(ui, occupant.id(ui), rect);
}

/// The place in the window of `ui` that dialogs keep free.
pub(crate) fn occupied(ui: &Ui) -> Option<Rect> {
    [Occupant::Controls, Occupant::Band]
        .into_iter()
        .filter_map(|occupant| state::look_up(ui, occupant.id(ui)))
        .reduce(|one: Rect, other| one.union(other))
}

#[cfg(test)]
mod tests;
