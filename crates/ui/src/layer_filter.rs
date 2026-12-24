// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which layers the list of objects takes its rows from.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Layer;
use spwk_track::api::TrackPlan;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::LabelPlace;

use crate::layer_name::layer_name;
use crate::layout_views::ViewContext;

/// The layers whose objects are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LayerFilter {
    /// Those that the plan shows.
    #[default]
    Shown,
    /// This one, even while the plan hides it.
    Only(ObjectId),
}

impl LayerFilter {
    /// The filter for `track`, which may no longer have the chosen layer.
    pub(crate) fn within(self, track: &TrackPlan) -> Self {
        match self {
            Self::Only(layer) if track.layer(layer).is_some() => self,
            Self::Only(_) | Self::Shown => Self::Shown,
        }
    }

    pub(crate) fn takes(self, layer: &Layer) -> bool {
        match self {
            Self::Shown => layer.is_visible,
            Self::Only(only) => layer.id == only,
        }
    }

    /// Adds the field with the choice to `ui`, unless the plan has only one layer that it shows;
    /// returns another choice once the user makes it.
    pub(crate) fn show(self, ui: &mut Ui, context: ViewContext<'_>) -> Option<Self> {
        let translator = context.translator;
        let layers = context.state.project.track().layers();
        if layers.len() < 2 && layers.iter().all(|layer| layer.is_visible) {
            return None;
        }
        let shown = translator.text(MessageId::new("objects-layers-shown"));
        let mut names = vec![shown.into_owned()];
        names.extend(layers.iter().map(|layer| option_name(layer, translator)));
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let choices = layers.iter().map(|layer| Self::Only(layer.id));
        let choices: Vec<_> = [Self::Shown].into_iter().chain(choices).collect();
        let place = choices.iter().position(|choice| *choice == self);
        let label = translator.text(MessageId::new("objects-layer"));
        let field = DropDown::new("layer", &label, &names).label_place(LabelPlace::Beside);
        let chosen = field.show(ui, context.kit, place.unwrap_or_default())?;
        choices.get(chosen).copied()
    }
}

/// The name of `layer`, which tells when the plan does not show it.
pub(crate) fn option_name(layer: &Layer, translator: &Translator) -> String {
    let name = layer_name(layer, translator);
    if layer.is_visible {
        return name.into_owned();
    }
    let arguments = Arguments::new().text("name", &name);
    translator.text_with(MessageId::new("objects-layer-hidden"), &arguments)
}
