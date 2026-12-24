// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `track`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_format_article::api::Degrees;
use spwk_format_article::api::GeometryValue;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Point;
use spwk_format_article::api::Text;
use spwk_format_article::api::Uuid;
use spwk_format_article::api::point;
use spwk_format_article::api::vector;
use spwk_geometry::api::Placement;
use spwk_project::api::ArticleUse;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Colour;
use spwk_track::api::Connection;
use spwk_track::api::DrawingObject;
use spwk_track::api::EndpointRef;
use spwk_track::api::ImportedAs;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;
use spwk_track::api::Piece;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;

use crate::parts::drawing::DrawingValue;
use crate::parts::id::Id;

/// The track plan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TrackPart {
    /// The layers, the lowest first; there is at least one.
    layers: Vec<LayerValue>,
    /// The track pieces.
    pieces: Vec<PieceValue>,
    /// The pairs of joined endpoints. No endpoint is in two of them.
    connections: Vec<ConnectionValue>,
    /// The drawing objects.
    drawings: Vec<DrawingValue>,
}

/// Two joined endpoints.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConnectionValue {
    /// The endpoints.
    ends: [EndpointValue; 2],
    /// The rails that the joint interrupts; without it both conduct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    insulated: Option<InsulatedValue>,
}

/// The rails that an insulated joint interrupts, seen from its first endpoint looking away from the
/// piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum InsulatedValue {
    Left,
    Right,
    Both,
}

/// A layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LayerValue {
    /// The ID, which no piece, drawing object or other layer has.
    id: Id,
    /// The name, which may be empty.
    name: Text,
    /// Whether the plan shows the layer.
    visible: bool,
    /// Whether the objects of the layer are locked.
    locked: bool,
    /// Whether the layer is a module.
    module: bool,
    /// The red, green and blue of its track in sRGB; without it the theme gives the colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    colour: Option<[u8; 3]>,
}

/// A track piece. It has an article, a geometry or, as flex track or as a part of an article, both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PieceValue {
    /// The ID, which no layer, drawing object or other piece has.
    id: Id,
    /// The layer that the piece lies on.
    layer: Id,
    /// The article, listed in the part `articles`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    article: Option<Uuid>,
    /// The shape of free track, of flex track as it was bent and cut, or of a part of an article.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    geometry: Option<GeometryValue>,
    /// Whether the piece was cut from an article that is no flex track; `false` if it is left out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    cut: bool,
    /// Where the piece lies.
    placement: PlacementValue,
    /// Whether the piece is locked.
    locked: bool,
    /// What a file that the piece was imported from says about it; only for free track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    imported_as: Option<ImportedValue>,
}

/// Where a piece of an imported layout comes from. Its shape is not that of an article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ImportedValue {
    /// The program that wrote the file.
    tool: Text,
    /// The brand, which may be empty.
    brand: Text,
    /// The article number, which may be empty.
    number: Text,
    /// The name, which may be empty.
    name: Text,
}

/// Where a shape lies: mirrored at its x axis if so, then turned about its origin, then moved.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlacementValue {
    /// Where the origin of the shape goes.
    at_mm: Point,
    /// The turn against the clock.
    rotation_deg: Degrees,
    /// Whether the shape is mirrored.
    mirrored: bool,
}

/// An endpoint of a piece.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EndpointValue {
    /// The piece.
    piece: Id,
    /// The place of the endpoint in the list of its geometry, from 0.
    endpoint: u32,
}

impl From<&TrackPlan> for TrackPart {
    fn from(plan: &TrackPlan) -> Self {
        Self {
            layers: plan.layers().iter().map(LayerValue::from).collect(),
            pieces: plan.pieces().map(|piece| piece.as_ref().into()).collect(),
            connections: plan.connections().map(ConnectionValue::from).collect(),
            drawings: plan
                .drawings()
                .map(|drawing| drawing.as_ref().into())
                .collect(),
        }
    }
}

impl From<&Layer> for LayerValue {
    fn from(layer: &Layer) -> Self {
        Self {
            id: layer.id.into(),
            name: layer.name.as_str().into(),
            visible: layer.is_visible,
            locked: layer.is_locked,
            module: layer.is_module,
            colour: layer.colour.map(|Colour(colour)| colour),
        }
    }
}

impl From<&Piece> for PieceValue {
    fn from(piece: &Piece) -> Self {
        let has_own_shape = !matches!(piece.source, Source::Article(_));
        let shape = piece.geometry.as_deref().filter(|_| has_own_shape);
        let placement = piece.placement;
        Self {
            id: piece.id.into(),
            layer: piece.layer.into(),
            article: piece.source.article().map(Uuid::from),
            geometry: shape.map(GeometryValue::from),
            cut: matches!(piece.source, Source::Cut(_)),
            placement: PlacementValue {
                at_mm: point(placement.offset()),
                rotation_deg: placement.rotation().into(),
                mirrored: placement.is_mirrored(),
            },
            locked: piece.is_locked,
            imported_as: piece.imported_as.as_deref().map(ImportedValue::from),
        }
    }
}

impl From<Connection> for ConnectionValue {
    fn from(connection: Connection) -> Self {
        Self {
            ends: connection.ends().map(EndpointValue::from),
            insulated: match connection.insulation() {
                Insulation::None => None,
                Insulation::Left => Some(InsulatedValue::Left),
                Insulation::Right => Some(InsulatedValue::Right),
                Insulation::Both => Some(InsulatedValue::Both),
            },
        }
    }
}

impl TryFrom<ConnectionValue> for Connection {
    type Error = Invalid;

    fn try_from(connection: ConnectionValue) -> Result<Self, Invalid> {
        let [one, other] = connection.ends;
        let insulation = match connection.insulated {
            None => Insulation::None,
            Some(InsulatedValue::Left) => Insulation::Left,
            Some(InsulatedValue::Right) => Insulation::Right,
            Some(InsulatedValue::Both) => Insulation::Both,
        };
        Ok(Self::insulated(
            one.try_into()?,
            other.try_into()?,
            insulation,
        ))
    }
}

impl From<EndpointRef> for EndpointValue {
    fn from(end: EndpointRef) -> Self {
        Self {
            piece: end.piece.into(),
            // No article has so many endpoints that the number would not fit.
            endpoint: u32::try_from(end.index.0).unwrap_or(u32::MAX),
        }
    }
}

impl TrackPart {
    /// The plan, in which a piece of an embedded article has the shape of that article.
    pub(crate) fn into_plan(self, articles: &[ArticleUse]) -> Result<TrackPlan, Invalid> {
        let shapes: BTreeMap<ArticleId, Arc<TrackGeometry>> = articles
            .iter()
            .filter_map(|article| match article {
                ArticleUse::Embedded(article) => {
                    Some((article.id, Arc::new(article.track.geometry.clone())))
                }
                ArticleUse::Referenced(_) | ArticleUse::Lost(_) => None,
            })
            .collect();
        let layers = self
            .layers
            .into_iter()
            .map(Layer::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let pieces = self
            .pieces
            .into_iter()
            .map(|piece| piece.into_piece(&shapes))
            .collect::<Result<Vec<_>, _>>()?;
        let drawings = self
            .drawings
            .into_iter()
            .map(DrawingObject::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let mut seen = BTreeSet::new();
        let ids = layers.iter().map(|layer| layer.id);
        let ids = ids.chain(pieces.iter().map(|piece| piece.id));
        let mut ids = ids.chain(drawings.iter().map(|drawing| drawing.id));
        if !ids.all(|id| seen.insert(id)) {
            return Err(Invalid);
        }
        let connections = self
            .connections
            .into_iter()
            .map(Connection::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        TrackPlan::from_parts(layers, pieces, connections)
            .and_then(|plan| plan.with_drawings(drawings))
            .or(Err(Invalid))
    }
}

impl TryFrom<LayerValue> for Layer {
    type Error = Invalid;

    fn try_from(layer: LayerValue) -> Result<Self, Invalid> {
        Ok(Self {
            id: layer.id.try_into()?,
            name: layer.name.0,
            is_visible: layer.visible,
            is_locked: layer.locked,
            is_module: layer.module,
            colour: layer.colour.map(Colour),
        })
    }
}

impl PieceValue {
    fn into_piece(
        self,
        shapes: &BTreeMap<ArticleId, Arc<TrackGeometry>>,
    ) -> Result<Piece, Invalid> {
        let article = self.article.map(ArticleId::try_from).transpose()?;
        let own = self.geometry.map(TrackGeometry::try_from).transpose()?;
        let (source, geometry) = match (article, own) {
            (Some(article), Some(own)) if self.cut => (Source::Cut(article), Some(Arc::new(own))),
            _ if self.cut => return Err(Invalid),
            (Some(article), Some(own)) => (Source::Flex(article), Some(Arc::new(own))),
            (Some(article), None) => {
                let shape = shapes.get(&article).map(Arc::clone);
                (Source::Article(article), shape)
            }
            (None, Some(own)) => (Source::Free, Some(Arc::new(own))),
            (None, None) => return Err(Invalid),
        };
        let imported_as = self.imported_as.map(|own| Arc::new(ImportedAs::from(own)));
        if imported_as.is_some() && source != Source::Free {
            return Err(Invalid);
        }
        let place = self.placement;
        let placement = Placement::new(vector(place.at_mm), place.rotation_deg.angle());
        Ok(Piece {
            id: self.id.try_into()?,
            source,
            geometry,
            placement: if place.mirrored {
                placement.mirrored()
            } else {
                placement
            },
            layer: self.layer.try_into()?,
            is_locked: self.locked,
            imported_as,
        })
    }
}

impl From<ImportedValue> for ImportedAs {
    fn from(own: ImportedValue) -> Self {
        Self {
            tool: own.tool.0,
            brand: own.brand.0,
            number: own.number.0,
            name: own.name.0,
        }
    }
}

impl From<&ImportedAs> for ImportedValue {
    fn from(own: &ImportedAs) -> Self {
        let text = |text: &String| Text::from(text.clone());
        Self {
            tool: text(&own.tool),
            brand: text(&own.brand),
            number: text(&own.number),
            name: text(&own.name),
        }
    }
}

impl TryFrom<EndpointValue> for EndpointRef {
    type Error = Invalid;

    fn try_from(end: EndpointValue) -> Result<Self, Invalid> {
        Ok(Self {
            piece: ObjectId::try_from(end.piece)?,
            index: EndpointIndex(usize::try_from(end.endpoint).or(Err(Invalid))?),
        })
    }
}
