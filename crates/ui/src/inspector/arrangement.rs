// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The layer and the lock of the selected objects.

use eframe::egui::Ui;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Object;
use spwk_ui_kit::api::FieldAccess;

use super::Inspected;
use super::fields::shared;
use crate::layer_name::layer_name;
use crate::project_desk::ProjectAccess;

impl Inspected<'_> {
    pub(super) fn layer(&self, ui: &mut Ui) -> Option<Edit> {
        let translator = self.context.translator;
        let layers = self.context.state.project.track().layers();
        let names: Vec<_> = layers
            .iter()
            .map(|layer| layer_name(layer, translator))
            .collect();
        let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
        let current = shared(self.objects.iter().copied().map(Object::layer));
        let shown = layers.iter().position(|layer| Some(layer.id) == current);
        let label = translator.text(MessageId::new("inspector-layer"));
        let chosen = self.choice(ui, "layer", &label, &names, shown)?;
        Some(Edit::MoveToLayer {
            pieces: self.ids(),
            layer: layers.get(chosen)?.id,
        })
    }

    pub(super) fn lock(&self, ui: &mut Ui) -> Option<Edit> {
        let is_locked = shared(self.objects.iter().copied().map(Object::is_locked));
        let access = if self.context.state.access == ProjectAccess::Editable {
            FieldAccess::Editable
        } else {
            FieldAccess::ReadOnly
        };
        let label = MessageId::new("inspector-locked");
        Some(Edit::SetLocked {
            pieces: self.ids(),
            is_locked: self.check(ui, label, is_locked, access)?,
        })
    }
}
