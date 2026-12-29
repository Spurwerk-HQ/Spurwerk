// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Elements that hold others, as assistive technology reads them.

use eframe::egui::Id;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::accesskit::Rect;
use eframe::egui::accesskit::Role;

/// What assistive technology reads for an element that holds others.
#[derive(Clone, Copy)]
pub(crate) struct Container<'a> {
    pub(crate) id: Id,
    pub(crate) role: Role,
    pub(crate) name: &'a str,
}

impl Container<'_> {
    /// Draws `content` into the container and tells assistive technology its role, name and place.
    ///
    /// egui gives a container no place, without which a screen magnifier cannot find it.
    pub(crate) fn show<T>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> T) -> T {
        let place = UiBuilder::new()
            .id_salt(self.id)
            .accessibility_role(self.role)
            .accessibility_label(self.name);
        ui.scope_builder(place, |ui| {
            let inner = content(ui);
            let rect = ui.min_rect();
            describe_bounds(ui, ui.unique_id(), rect);
            inner
        })
        .inner
    }
}

/// Gives a shared group the location of its explicitly identified scope.
pub(crate) fn locate(ui: &Ui, id: Id) {
    if let Some(group) = ui.ctx().read_response(id) {
        describe_bounds(ui, id, group.rect);
    }
}

fn describe_bounds(ui: &Ui, id: Id, rect: eframe::egui::Rect) {
    ui.accesskit_node_builder(id, |node| {
        node.set_bounds(Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}
