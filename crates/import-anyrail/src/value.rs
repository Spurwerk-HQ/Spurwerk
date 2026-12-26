// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an archive holds: objects with the fields that are used.

use crate::schema::ClassLayout;
use crate::schema::Name;

/// The place of an object among the objects of its archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ObjectId(pub(crate) usize);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    /// A pointer to nothing, or a value that is only passed over.
    Nothing,
    Whole(i32),
    Number(f64),
    Text(String),
    Object(ObjectId),
    /// The members of a collection, or the two halves of a pair.
    List(Vec<Self>),
}

#[derive(Clone, Debug)]
pub(crate) struct Object {
    pub(crate) class: &'static ClassLayout,
    pub(crate) fields: Vec<(Name, Value)>,
}

/// All objects of an archive in the order in which they start.
#[derive(Clone, Debug, Default)]
pub(crate) struct Objects(Vec<Object>);

impl Objects {
    pub(crate) const fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn add(&mut self, class: &'static ClassLayout) -> ObjectId {
        let id = ObjectId(self.0.len());
        self.0.push(Object {
            class,
            fields: Vec::new(),
        });
        id
    }

    pub(crate) fn class(&self, id: ObjectId) -> Option<&'static ClassLayout> {
        self.0.get(id.0).map(|object| object.class)
    }

    /// Gives an object a field. A base gives it all of its own fields.
    pub(crate) fn set(&mut self, id: ObjectId, name: Name, value: Value) {
        let fields = match (name, &value) {
            (Name::Base, Value::Object(base)) => self
                .0
                .get(base.0)
                .map_or_else(Vec::new, |base| base.fields.clone()),
            _other => vec![(name, value)],
        };
        if let Some(object) = self.0.get_mut(id.0) {
            object.fields.extend(fields);
        }
    }

    pub(crate) fn node(&self, id: ObjectId) -> Option<Node<'_>> {
        let object = self.0.get(id.0)?;
        Some(Node {
            objects: self,
            object,
            id,
        })
    }
}

/// An object with the way to the objects it leads to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Node<'a> {
    objects: &'a Objects,
    object: &'a Object,
    pub(crate) id: ObjectId,
}

impl<'a> Node<'a> {
    pub(crate) const fn class(self) -> &'static ClassLayout {
        self.object.class
    }

    fn value(self, name: Name) -> Option<&'a Value> {
        let field = self.object.fields.iter().find(|(own, _)| *own == name);
        field.map(|(_, value)| value)
    }

    pub(crate) fn number(self, name: Name) -> Option<f64> {
        match self.value(name)? {
            Value::Number(number) => Some(*number),
            Value::Whole(number) => Some(f64::from(*number)),
            Value::Nothing | Value::Text(_) | Value::Object(_) | Value::List(_) => None,
        }
    }

    pub(crate) fn whole(self, name: Name) -> Option<i32> {
        match self.value(name)? {
            Value::Whole(number) => Some(*number),
            Value::Nothing
            | Value::Number(_)
            | Value::Text(_)
            | Value::Object(_)
            | Value::List(_) => None,
        }
    }

    /// Whether a switch is on; one that the version lacks is off.
    pub(crate) fn is_on(self, name: Name) -> bool {
        self.whole(name).is_some_and(|value| value != 0)
    }

    /// The text of a field, trimmed; empty where the version lacks it.
    pub(crate) fn text(self, name: Name) -> &'a str {
        match self.value(name) {
            Some(Value::Text(text)) => text.trim(),
            _other => "",
        }
    }

    /// The lines of text of a field.
    pub(crate) fn texts(self, name: Name) -> impl Iterator<Item = &'a str> {
        self.members(name).iter().filter_map(|value| match value {
            Value::Text(text) => Some(text.as_str()),
            Value::Nothing
            | Value::Whole(_)
            | Value::Number(_)
            | Value::Object(_)
            | Value::List(_) => None,
        })
    }

    fn members(self, name: Name) -> &'a [Value] {
        match self.value(name) {
            Some(Value::List(members)) => members,
            _other => &[],
        }
    }

    fn resolve(self, value: &Value) -> Option<Self> {
        match value {
            Value::Object(id) => self.objects.node(*id),
            Value::Nothing
            | Value::Whole(_)
            | Value::Number(_)
            | Value::Text(_)
            | Value::List(_) => None,
        }
    }

    /// The object that a field leads to.
    pub(crate) fn object(self, name: Name) -> Option<Self> {
        self.resolve(self.value(name)?)
    }

    /// The objects that a collection leads to.
    pub(crate) fn objects(self, name: Name) -> impl Iterator<Item = Self> {
        let members = self.members(name).iter();
        members.filter_map(move |value| self.resolve(value))
    }

    /// The pairs of objects in a collection. A half that leads to no object is `None`.
    pub(crate) fn pairs(self, name: Name) -> impl Iterator<Item = (Option<Self>, Option<Self>)> {
        let members = self.members(name).iter();
        members.filter_map(move |value| match value {
            Value::List(halves) => match halves.as_slice() {
                [first, second] => Some((self.resolve(first), self.resolve(second))),
                _other => None,
            },
            Value::Nothing
            | Value::Whole(_)
            | Value::Number(_)
            | Value::Text(_)
            | Value::Object(_) => None,
        })
    }

    pub(crate) fn count(self, name: Name) -> usize {
        self.members(name).len()
    }
}
