// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What stands on the layers of a plan, each thing once and with a number.

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_shared_kernel::api::shortened;
use spwk_track::api::ImportedAs;
use spwk_track::api::Purpose;

use crate::budget::Spent;
use crate::label;
use crate::label::Titles;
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

/// The most characters of the name of a layer, since many layers may share it. One more than a
/// Project stores still tells that the name was longer.
const LONGEST_NAME: usize = LONGEST_TEXT + 1;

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
    /// What stands on a layer, by the layers that were read.
    holders: BTreeSet<ObjectId>,
    titles: Titles<'a>,
}

impl<'a> Plan<'a> {
    /// Reads a plan.
    ///
    /// # Errors
    ///
    /// The error says that it has more than [`ImportedLayout::MOST_LAYERS`] or too long titles.
    pub(crate) fn new(plan: Node<'a>) -> Result<Self, ImportError> {
        if plan.count(Name::Layers) > ImportedLayout::MOST_LAYERS {
            return Err(ImportError::TooLarge);
        }
        let mut made = Self::default();
        for (layer, elements) in plan.pairs(Name::Layers) {
            made.layers.push(ImportedLayer {
                name: layer.map_or_else(String::new, |layer| {
                    label::clean(shortened(layer.text(Name::Text), LONGEST_NAME))
                }),
                is_visible: layer.is_none_or(|layer| layer.is_on(Name::IsVisible)),
                is_locked: layer.is_some_and(|layer| layer.is_on(Name::Locked)),
                is_module: false,
                colour: None,
            });
            if let Some(elements) = elements
                && made.holders.insert(elements.id)
            {
                made.add_all(elements)?;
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
            made.add_all(plan)?;
        }
        Ok(made)
    }

    /// Adds everything that a layer, or a plan without layers, holds.
    fn add_all(&mut self, holder: Node<'a>) -> Result<(), ImportError> {
        for element in members(holder) {
            if self.seen.insert(element.id) {
                self.add(element).or(Err(ImportError::TooLarge))?;
            }
        }
        Ok(())
    }

    fn add(&mut self, element: Node<'a>) -> Result<(), Spent> {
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
                    drawn.title = self.titles.of_group(node)?;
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
            return Ok(());
        }
        drawn.members.sort_by(|one, other| {
            let order = order(*one).total_cmp(&order(*other));
            order.then(one.id.cmp(&other.id))
        });
        if let ([part], None) = (drawn.members.as_slice(), &drawn.title) {
            drawn.title = label::of_part(*part);
        }
        self.push(ThingKind::Drawing(drawn));
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::object::PRODUCT;
    use crate::schema::object::TEXT;
    use crate::schema::plan::PLAN;
    use crate::value::Objects;
    use crate::value::Value;

    #[test]
    fn products_of_one_kind_share_their_title() {
        let mut objects = Objects::default();
        let kind = objects.add(&PRODUCT).unwrap();
        objects.set(kind, Name::Article, Value::Text("B-1".to_owned()));
        let products = [(); 2].map(|()| {
            let text = objects.add(&TEXT).unwrap();
            let product = objects.add(&PRODUCT).unwrap();
            objects.set(product, Name::Base, Value::Object(kind));
            objects.set(product, Name::Texts, Value::List(vec![Value::Object(text)]));
            Value::Object(product)
        });
        let plan = objects.add(&PLAN).unwrap();
        objects.set(plan, Name::Products, Value::List(products.to_vec()));

        let plan = Plan::new(objects.node(plan).unwrap()).unwrap();
        let titles: Vec<_> = plan
            .things
            .iter()
            .map(|thing| match &thing.kind {
                ThingKind::Drawing(drawn) => drawn.title.clone().unwrap(),
                ThingKind::Track(part) => panic!("{part:?}"),
            })
            .collect();
        let [one, other] = titles.as_slice() else {
            panic!("{titles:?}");
        };
        assert_eq!(one.number, "B-1");
        assert!(Arc::ptr_eq(one, other));
    }

    #[test]
    fn the_titles_of_a_plan_have_a_limit_of_bytes() {
        const MEBIBYTE: usize = 1024 * 1024;
        let layout = |products: usize| {
            let mut objects = Objects::default();
            let name = objects.add(&TEXT).unwrap();
            let long = "x".repeat(MEBIBYTE - 1);
            objects.set(name, Name::Text, Value::Text(long));
            let names = objects.add(&TEXT).unwrap();
            let name = Value::List(vec![Value::Nothing, Value::Object(name)]);
            objects.set(names, Name::Texts, Value::List(vec![name]));
            let products = (0..products).map(|_| {
                let product = objects.add(&PRODUCT).unwrap();
                let fields = [
                    (Name::Article, Value::Text("B".to_owned())),
                    (Name::Names, Value::Object(names)),
                ];
                for (name, value) in fields {
                    objects.set(product, name, value);
                }
                Value::Object(product)
            });
            let products = products.collect();
            let plan = objects.add(&PLAN).unwrap();
            objects.set(plan, Name::Products, Value::List(products));
            Plan::new(objects.node(plan).unwrap()).err()
        };
        assert_eq!(layout(32), None);
        assert_eq!(layout(33), Some(ImportError::TooLarge));
    }
}
