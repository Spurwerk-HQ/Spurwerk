// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What stands on the layers of a plan, each thing once and with a number.

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_ports_interchange::api::ImportedLayer;
use spwk_track::api::ImportedAs;
use spwk_track::api::Purpose;

use crate::label;
use crate::part;
use crate::schema::Name;
use crate::schema::object;
use crate::schema::part::PART;
use crate::value::Node;
use crate::value::ObjectId;

/// The collections of things on a layer or in a group.
const COLLECTIONS: [Name; 6] = [
    Name::Elements,
    Name::Parts,
    Name::Products,
    Name::Texts,
    Name::Rulers,
    Name::Groups,
];

/// Something on a layer.
#[derive(Clone, Debug)]
pub(crate) struct Thing<'a> {
    /// Its number in the plan, from 1.
    pub(crate) number: usize,
    /// The number of its layer, from 0.
    pub(crate) layer: usize,
    pub(crate) kind: ThingKind<'a>,
}

impl Thing<'_> {
    /// The higher, the further in front among the drawings. Track lies above all of them.
    pub(crate) fn order(&self) -> f64 {
        match &self.kind {
            ThingKind::Track(_) => f64::INFINITY,
            ThingKind::Drawing(drawn) => drawn.order,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum ThingKind<'a> {
    /// A part with track.
    Track(Node<'a>),
    Drawing(DrawnThing<'a>),
}

/// Drawings that are one object.
#[derive(Clone, Debug)]
pub(crate) struct DrawnThing<'a> {
    /// The higher, the further in front.
    pub(crate) order: f64,
    pub(crate) title: Option<Arc<ImportedAs>>,
    pub(crate) purpose: Purpose,
    /// The parts, lines, areas, texts and rulers, the lowest first.
    pub(crate) members: Vec<Node<'a>>,
}

/// The layers of a plan and what stands on them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Plan<'a> {
    pub(crate) layers: Vec<ImportedLayer>,
    pub(crate) things: Vec<Thing<'a>>,
    seen: BTreeSet<ObjectId>,
}

impl<'a> Plan<'a> {
    pub(crate) fn new(plan: Node<'a>) -> Self {
        let mut made = Self::default();
        for (layer, elements) in plan.pairs(Name::Layers) {
            made.layers.push(ImportedLayer {
                name: layer.map_or_else(String::new, |layer| label::clean(layer.text(Name::Text))),
                is_visible: layer.is_none_or(|layer| layer.is_on(Name::IsVisible)),
                is_locked: layer.is_some_and(|layer| layer.is_on(Name::Locked)),
                is_module: false,
                colour: None,
            });
            if let Some(elements) = elements {
                made.add_all(elements);
            }
        }
        if made.layers.is_empty() {
            made.layers.push(ImportedLayer {
                name: String::new(),
                is_visible: true,
                is_locked: false,
                is_module: false,
                colour: None,
            });
            made.add_all(plan);
        }
        made
    }

    /// Adds everything that a layer, or a plan without layers, holds.
    fn add_all(&mut self, holder: Node<'a>) {
        for element in members(holder) {
            if self.seen.insert(element.id) {
                self.add(element);
            }
        }
    }

    fn add(&mut self, element: Node<'a>) {
        let mut drawn = DrawnThing {
            order: order(element),
            title: None,
            purpose: Purpose::Sketch,
            members: Vec::new(),
        };
        // Groups may hold groups, and a broken file may close a circle.
        let mut open = vec![element];
        while let Some(node) = open.pop() {
            let class = node.class();
            if class == &object::GROUP || class == &object::PRODUCT {
                if class == &object::PRODUCT {
                    drawn.purpose = Purpose::Building;
                }
                if drawn.title.is_none() {
                    drawn.title = label::of_group(node);
                }
                let held = members(node).chain(node.object(Name::Group));
                let new = held.filter(|member| self.seen.insert(member.id));
                open.extend(new.collect::<Vec<_>>());
            } else if class == &PART && part::has_track(node) {
                self.push(ThingKind::Track(node));
            } else {
                if class == &PART {
                    drawn.purpose = Purpose::Building;
                }
                drawn.members.push(node);
            }
        }
        if drawn.members.is_empty() {
            return;
        }
        drawn.members.sort_by(|one, other| {
            let order = order(*one).total_cmp(&order(*other));
            order.then(one.id.cmp(&other.id))
        });
        if let ([part], None) = (drawn.members.as_slice(), &drawn.title) {
            drawn.title = label::of_part(*part);
        }
        self.push(ThingKind::Drawing(drawn));
    }

    fn push(&mut self, kind: ThingKind<'a>) {
        self.things.push(Thing {
            number: self.things.len() + 1,
            layer: self.layers.len().saturating_sub(1),
            kind,
        });
    }
}

/// Everything that a layer or a group holds itself.
fn members(holder: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let plain = COLLECTIONS
        .into_iter()
        .flat_map(move |name| holder.objects(name));
    // Up to plan version 10, lines and rulers stand behind their order.
    let ordered = [Name::FreeLines, Name::Rulers].into_iter();
    let ordered = ordered.flat_map(move |name| holder.pairs(name));
    let ordered = ordered.filter_map(|(_order, member)| member);
    plain.chain(holder.objects(Name::FreeLines)).chain(ordered)
}

fn order(element: Node<'_>) -> f64 {
    element.number(Name::Order).unwrap_or_default()
}
