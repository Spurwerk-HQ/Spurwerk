// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! For which pieces the list of parts counts.

use std::collections::BTreeSet;

use eframe::egui::Ui;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Piece;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::Selection;

use crate::choice::Choice;
use crate::layer_filter::option_name;
use crate::layout_views::ViewContext;

/// The pieces whose parts are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PartFilter {
    /// Those of all layers.
    #[default]
    Whole,
    /// Those that are selected.
    Selected,
    /// Those of this layer.
    Layer(ObjectId),
}

/// The pieces that a filter lets through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TakenPieces {
    All,
    Layer(ObjectId),
    Only(BTreeSet<ObjectId>),
}

impl TakenPieces {
    pub(crate) fn takes(&self, piece: &Piece) -> bool {
        match self {
            Self::All => true,
            Self::Layer(layer) => piece.layer == *layer,
            Self::Only(pieces) => pieces.contains(&piece.id),
        }
    }
}

impl PartFilter {
    /// The filter for `track`, which may no longer have the chosen layer.
    pub(crate) fn within(self, track: &TrackPlan) -> Self {
        match self {
            Self::Layer(layer) if track.layer(layer).is_none() => Self::Whole,
            Self::Layer(_) | Self::Selected | Self::Whole => self,
        }
    }

    /// What it lets through now.
    pub(crate) fn pieces(self, selection: &Selection) -> TakenPieces {
        match self {
            Self::Whole => TakenPieces::All,
            Self::Layer(layer) => TakenPieces::Layer(layer),
            Self::Selected => TakenPieces::Only(selection.objects().clone()),
        }
    }

    /// What the list says when it is empty.
    pub(crate) fn reason_for_none(self, project: &Project) -> MessageId {
        if project.track().pieces().next().is_none() {
            return MessageId::new("parts-empty");
        }
        match self {
            Self::Whole => MessageId::new("parts-empty"),
            Self::Selected => MessageId::new("parts-none-selected"),
            Self::Layer(_) => MessageId::new("parts-none-on-layer"),
        }
    }

    /// Adds the field with the choice to `ui`; returns another choice once the user makes it.
    pub(crate) fn show(self, ui: &mut Ui, context: ViewContext<'_>) -> Option<Self> {
        let translator = context.translator;
        let text = |id| translator.text(id).into_owned();
        let layers = context.state.project.track().layers();
        let layers = if layers.len() > 1 { layers } else { &[] };
        let layers = layers.iter();
        let layers = layers.map(|layer| (option_name(layer, translator), Self::Layer(layer.id)));
        let options = [
            (text(MessageId::new("parts-of-all")), Self::Whole),
            (text(MessageId::new("parts-of-selection")), Self::Selected),
        ];
        let label = MessageId::new("parts-of");
        Choice::new(label).label_beside().show(
            ui,
            (context.kit, translator),
            options.into_iter().chain(layers),
            self,
        )
    }
}
