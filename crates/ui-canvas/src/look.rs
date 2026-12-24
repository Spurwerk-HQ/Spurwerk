// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The colours and widths of the plan (design system 14 §2).

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::Color32;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_track::api::Piece;
use spwk_ui_kit::api::Kit;

/// What the look of the track depends on besides the pieces.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Look {
    /// The colour of each layer that is seen and whether it takes input.
    layers: BTreeMap<ObjectId, ([u8; 4], Input)>,
    pub(crate) sleepers: [u8; 4],
    /// The least width of the centre line in points.
    pub(crate) centre_line: f32,
    /// The least width of a rail in points.
    pub(crate) rail: f32,
    /// The gauge of track whose article gives none.
    gauge: Option<Length>,
}

impl Look {
    pub(crate) fn of(project: &Project, kit: &Kit) -> Self {
        let layers = project.track().layers().iter();
        let own = kit.colour(ColourToken::TextPrimary).to_array();
        let locked = kit.colour(ColourToken::TextDisabled).to_array();
        Self {
            layers: layers
                .filter(|layer| layer.is_visible)
                .map(|layer| {
                    let look = match (layer.is_locked, layer.colour) {
                        (true, _) => (locked, Input::Ignored),
                        (false, Some(colour)) => {
                            let [red, green, blue] = colour.0;
                            let colour = Color32::from_rgb(red, green, blue).to_array();
                            (colour, Input::Taken)
                        }
                        (false, None) => (own, Input::Taken),
                    };
                    (layer.id, look)
                })
                .collect(),
            sleepers: kit.colour(ColourToken::BorderControl).to_array(),
            centre_line: kit.length(LengthToken::StrokeIcon),
            rail: kit.length(LengthToken::StrokeHairline),
            gauge: project.settings().gauge(),
        }
    }

    /// The colour of the objects of a layer and whether they take input, or `None` if the layer is
    /// hidden.
    pub(crate) fn of_layer(&self, layer: ObjectId) -> Option<([u8; 4], Input)> {
        self.layers.get(&layer).copied()
    }

    /// The gauge of track of no article, if the Project says it.
    pub(crate) const fn new_gauge(&self) -> Option<Length> {
        self.gauge
    }

    /// The gauge of a piece, as far as it is known.
    pub(crate) fn gauge(&self, project: &Project, piece: &Piece) -> Option<Length> {
        let article = piece.source.article().and_then(|id| project.article(id));
        match article {
            Some(ArticleUse::Embedded(article)) => Some(article.track.gauge),
            Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => self.gauge,
        }
    }
}

/// A piece with what its look needs.
#[derive(Clone, Debug)]
pub(crate) struct DrawnPiece {
    pub(crate) piece: Arc<Piece>,
    pub(crate) colour: [u8; 4],
    pub(crate) gauge: Option<Length>,
    /// Whether the user can choose the piece.
    pub(crate) input: Input,
}

/// Whether the pieces of a layer react to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Input {
    Taken,
    Ignored,
}
