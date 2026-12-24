// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::article_shapes::{self, ArticleShapes};
use crate::issue::{self, Issue};
use crate::plan::{ArticleId, Definition, Layer, ObjectNumber, PlacedObject, Plan};
use crate::pose::Pose;
use crate::shape::Shape;

/// Grade value of a rise as long as the way.
const PER_MILLE: f64 = 1000.0;
/// Library articles whose number is Tillig's H0 Elite article number less
/// [`TILLIG_NUMBER_OFFSET`].
const TILLIG_ELITE_ARTICLES: std::ops::RangeInclusive<u16> = 5100..=5399;
/// Difference between Tillig's H0 Elite article numbers and the library's numbers.
const TILLIG_NUMBER_OFFSET: u32 = 80_000;

/// A plan in the terms of a track plan: items with geometry, endpoints and joints.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The layers of the plan.
    pub layers: Vec<Layer>,
    /// One item per object of the plan, in the plan's order.
    pub items: Vec<Item>,
    /// Everything the import could not resolve or found inconsistent.
    pub issues: Vec<Issue>,
}

/// Something placed on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Number of the object in the plan.
    pub number: ObjectNumber,
    /// The placed article.
    pub article: Article,
    /// Zero-based layer.
    pub layer: usize,
    /// Whether the item lies hidden, such as in a tunnel.
    pub hidden: bool,
    /// Position and direction of the item's anchor.
    pub pose: Pose,
    /// Height in millimetres; for track, each endpoint has its own.
    pub height: f64,
    /// What the item is.
    pub content: Content,
}

impl Item {
    /// The endpoints of a track piece; empty for everything else.
    #[must_use]
    pub fn endpoints(&self) -> &[Endpoint] {
        match &self.content {
            Content::Track(endpoints) => endpoints,
            Content::Drawing(_) | Content::UnknownDrawing(_) | Content::LibraryObject => &[],
        }
    }
}

/// What is known about a placed article.
#[derive(Clone, Debug, PartialEq)]
pub struct Article {
    /// Number in the plan.
    pub id: ArticleId,
    /// Name, if the plan defines the article itself.
    pub name: Option<String>,
    /// Manufacturer's article number.
    pub number: ArticleNumber,
}

/// Where a manufacturer's article number comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum ArticleNumber {
    /// The plan states the number.
    Stated(String),
    /// The number follows from the library number and needs the user's confirmation.
    Inferred(String),
    /// The plan does not reveal the number.
    Unknown,
}

/// What an [`Item`] is.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Content {
    /// A track piece with its endpoints.
    Track(Vec<Endpoint>),
    /// A line or text the plan defines itself.
    Drawing(Shape),
    /// A line or text with unknown drawing instructions.
    UnknownDrawing(String),
    /// An article of the program's library that is not track, such as a building or tree.
    LibraryObject,
}

/// A point of a track piece where another connects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Endpoint {
    /// Position and direction out of the piece, if known.
    pub pose: Option<Pose>,
    /// Where the pose comes from.
    pub source: EndpointSource,
    /// Height in millimetres, if known.
    pub height: Option<f64>,
    /// The endpoint connected here.
    pub joined_to: Option<EndpointRef>,
}

/// Where the pose of an [`Endpoint`] comes from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndpointSource {
    /// Stored in the plan.
    Plan,
    /// Calculated from the plan's own definition of the article.
    Definition,
    /// Calculated from the learnt shape of the article.
    LearntShape,
    /// Taken from the connected endpoint.
    Neighbour,
    /// Not known.
    Unresolved,
}

/// Names an endpoint of a track piece.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EndpointRef {
    /// The track piece.
    pub object: ObjectNumber,
    /// Zero-based endpoint of the piece.
    pub endpoint: usize,
}

impl Layout {
    /// Converts a plan, with the geometry of library articles taken from `shapes`.
    #[must_use]
    pub fn from_plan(plan: &Plan, shapes: &ArticleShapes) -> Self {
        let mut items: Vec<Item> = article_shapes::numbered(plan)
            .map(|(number, object)| import_object(plan, shapes, number, object))
            .collect();
        resolve_from_neighbours(&mut items);
        for (item, object) in items.iter_mut().zip(&plan.objects) {
            if let Content::Track(endpoints) = &mut item.content {
                let heights = endpoint_heights(object, endpoints);
                for (endpoint, height) in endpoints.iter_mut().zip(heights) {
                    endpoint.height = height;
                }
            }
        }
        let issues = items
            .iter()
            .flat_map(|item| issue::find_issues(item, plan, &items))
            .collect();
        Self {
            layers: plan.layers.clone(),
            items,
            issues,
        }
    }
}

/// Gives endpoints without a pose that of the endpoint they are connected to.
fn resolve_from_neighbours(items: &mut [Item]) {
    let resolved: Vec<(EndpointRef, Pose)> = items
        .iter()
        .flat_map(|item| {
            let unresolved = item
                .endpoints()
                .iter()
                .enumerate()
                .filter(|(_, e)| e.pose.is_none());
            unresolved.map(|(endpoint, e)| {
                (
                    EndpointRef {
                        object: item.number,
                        endpoint,
                    },
                    e,
                )
            })
        })
        .filter_map(|(at, endpoint)| {
            let pose = find_endpoint(items, endpoint.joined_to?)?.pose?;
            Some((at, pose.reversed()))
        })
        .collect();
    for (at, pose) in resolved {
        let Some(Content::Track(endpoints)) = items
            .get_mut(at.object.index())
            .map(|item| &mut item.content)
        else {
            continue;
        };
        if let Some(endpoint) = endpoints.get_mut(at.endpoint) {
            endpoint.pose = Some(pose);
            endpoint.source = EndpointSource::Neighbour;
        }
    }
}

fn import_object(
    plan: &Plan,
    shapes: &ArticleShapes,
    number: ObjectNumber,
    object: &PlacedObject,
) -> Item {
    let definition = plan.definition(object.article);
    let shape = definition.map(|definition| Shape::from_drawing(&definition.drawing));
    let content = if object.connections.is_empty() {
        match (shape, definition) {
            (Some(Ok(shape)), _) => Content::Drawing(shape),
            (_, Some(definition)) => Content::UnknownDrawing(definition.drawing.clone()),
            (_, None) => Content::LibraryObject,
        }
    } else {
        let shape = shape.and_then(Result::ok);
        Content::Track(import_endpoints(
            plan,
            shapes,
            number,
            object,
            shape.as_ref(),
        ))
    };
    Item {
        number,
        article: import_article(object.article, definition),
        layer: usize::from(object.layer),
        hidden: object.is_hidden(),
        pose: article_shapes::anchor_pose(object),
        height: object.height.into(),
        content,
    }
}

fn import_article(id: ArticleId, definition: Option<&Definition>) -> Article {
    let number = match definition {
        Some(definition) if !definition.article_number.is_empty() => {
            ArticleNumber::Stated(definition.article_number.clone())
        }
        None if TILLIG_ELITE_ARTICLES.contains(&id.0) => {
            ArticleNumber::Inferred((TILLIG_NUMBER_OFFSET + u32::from(id.0)).to_string())
        }
        _ => ArticleNumber::Unknown,
    };
    Article {
        id,
        name: definition.map(|definition| definition.name.clone()),
        number,
    }
}

fn import_endpoints(
    plan: &Plan,
    shapes: &ArticleShapes,
    number: ObjectNumber,
    object: &PlacedObject,
    shape: Option<&Shape>,
) -> Vec<Endpoint> {
    let anchor = usize::from(object.anchor);
    let anchor_pose = article_shapes::anchor_pose(object);
    let import_endpoint = |(index, connection): (usize, &Option<ObjectNumber>)| {
        let (local, source) = if index == anchor {
            (Some(Pose::default().reversed()), EndpointSource::Plan)
        } else if let Some(Shape::FlexTrack { far_end }) = shape {
            let pose = if anchor == 0 {
                *far_end
            } else {
                article_shapes::seen_from_far_end(*far_end)
            };
            (Some(pose), EndpointSource::Definition)
        } else {
            match shapes.endpoint(object.article, anchor, index) {
                Some(pose) => (Some(pose), EndpointSource::LearntShape),
                None => (None, EndpointSource::Unresolved),
            }
        };
        let joined_to = connection.and_then(|neighbour| {
            let endpoint = article_shapes::matching_endpoint(plan.object(neighbour)?, number)?;
            Some(EndpointRef {
                object: neighbour,
                endpoint,
            })
        });
        let pose = local.map(|local| anchor_pose.place(local));
        Endpoint {
            pose,
            source,
            height: None,
            joined_to,
        }
    };
    object
        .connections
        .iter()
        .enumerate()
        .map(import_endpoint)
        .collect()
}

/// The heights of the endpoints; `None` where a grade leads to an endpoint without a position.
fn endpoint_heights(object: &PlacedObject, endpoints: &[Endpoint]) -> Vec<Option<f64>> {
    let height = f64::from(object.height);
    let far_value = f64::from(object.far_height_or_grade);
    match endpoints {
        [_] => vec![Some(height)],
        [_, _] => vec![Some(height), Some(far_value)],
        _ => {
            let start = endpoints.first().and_then(|endpoint| endpoint.pose);
            let grade = far_value / PER_MILLE;
            let height_at = |endpoint: &Endpoint| match (start, endpoint.pose) {
                _ if object.far_height_or_grade == 0 => Some(height),
                (Some(start), Some(end)) => Some(height + grade * start.reversed().relative(end).x),
                _ => None,
            };
            endpoints.iter().map(height_at).collect()
        }
    }
}
/// The endpoint a reference names, if it exists.
pub(crate) fn find_endpoint(items: &[Item], endpoint: EndpointRef) -> Option<&Endpoint> {
    items
        .get(endpoint.object.index())?
        .endpoints()
        .get(endpoint.endpoint)
}
