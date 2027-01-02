// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes files in every version that is read, so that the tests need no plan of a user.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::byte_reader::Word;
use crate::schema::ClassLayout;
use crate::schema::Name;
use crate::schema::Registration;
use crate::schema::Type;
use crate::schema::plan;

/// A value for a field.
#[derive(Clone, Debug)]
pub(crate) enum Put {
    Whole(i32),
    Number(f64),
    Text(String),
    List(Vec<Self>),
    Object(TestObject),
}

impl From<i32> for Put {
    fn from(number: i32) -> Self {
        Self::Whole(number)
    }
}

impl From<f64> for Put {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<&str> for Put {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<TestObject> for Put {
    fn from(object: TestObject) -> Self {
        Self::Object(object)
    }
}

impl From<&TestObject> for Put {
    fn from(object: &TestObject) -> Self {
        Self::Object(object.clone())
    }
}

impl<T: Into<Self>> From<Vec<T>> for Put {
    fn from(members: Vec<T>) -> Self {
        Self::List(members.into_iter().map(T::into).collect())
    }
}

/// An object to write. Its clones are the same object, which a file holds once. It may have
/// fields that only some versions of its class store, and those of its bases.
#[derive(Clone, Debug)]
pub(crate) struct TestObject(Rc<(&'static ClassLayout, Vec<(Name, Put)>)>);

impl TestObject {
    pub(crate) fn new(
        class: &'static ClassLayout,
        fields: impl IntoIterator<Item = (Name, Put)>,
    ) -> Self {
        Self(Rc::new((class, fields.into_iter().collect())))
    }

    /// Another object with this field added or changed.
    pub(crate) fn with(&self, name: Name, value: impl Into<Put>) -> Self {
        let (class, fields) = &*self.0;
        let others = fields.iter().filter(|(own, _)| *own != name).cloned();
        Self::new(class, others.chain([(name, value.into())]))
    }

    pub(crate) fn field(&self, name: Name) -> Option<&Put> {
        let field = self.0.1.iter().find(|(own, _)| *own == name);
        field.map(|(_, value)| value)
    }
}

/// How a file is written.
#[derive(Clone, Debug)]
pub(crate) struct Edition {
    pub(crate) library: u8,
    pub(crate) word: Word,
    /// Which version of each class is written, counted among those that are read; the last one
    /// where a class has fewer.
    pub(crate) step: usize,
    /// The versions of single classes.
    pub(crate) versions: BTreeMap<&'static str, u32>,
}

impl Edition {
    pub(crate) const LAST: Self = Self {
        library: 17,
        word: Word::Eight,
        step: usize::MAX,
        versions: BTreeMap::new(),
    };

    /// The file with this plan.
    pub(crate) fn file(&self, plan: &TestObject) -> Vec<u8> {
        let mut writer = Writer {
            edition: self,
            bytes: Vec::new(),
            classes: BTreeMap::new(),
            told: Vec::new(),
            objects: BTreeMap::new(),
            number: 0,
        };
        writer.head();
        let file = TestObject::new(&plan::FILE, [(Name::Plan, plan.into())]);
        writer.value(Type::Object(&plan::FILE), Some(&file.into()));
        writer.bytes
    }

    fn version(&self, class: &ClassLayout) -> u32 {
        let last = class.versions.len() - 1;
        let usual = class.versions[self.step.min(last)];
        self.versions.get(class.name).copied().unwrap_or(usual)
    }
}

struct Writer<'a> {
    edition: &'a Edition,
    bytes: Vec<u8>,
    classes: BTreeMap<Type, i16>,
    /// The classes whose version stands in the file.
    told: Vec<Type>,
    /// The numbers of the objects, by where they lie in memory and as which class.
    objects: BTreeMap<(usize, &'static str), u32>,
    number: u32,
}

impl Writer<'_> {
    fn head(&mut self) {
        let signature = b"serialization::archive";
        self.count(signature.len());
        self.bytes.extend(signature);
        self.bytes.push(self.edition.library);
        if self.edition.library > 7 {
            self.bytes.push(0);
        }
        self.bytes.extend([4, 4, 4, 8, 1, 0, 0, 0]);
        self.text("AnyRail");
    }

    fn count(&mut self, count: usize) {
        let bytes = u64::try_from(count).unwrap().to_le_bytes();
        self.bytes.extend(&bytes[..self.edition.word.bytes()]);
    }

    fn text(&mut self, text: &str) {
        self.count(text.len());
        self.bytes.extend(text.as_bytes());
    }

    fn whole(&mut self, value: Option<&Put>) {
        let number = match value {
            None => 0,
            Some(Put::Whole(number)) => *number,
            other => panic!("{other:?}"),
        };
        self.bytes.extend(number.to_le_bytes());
    }

    fn value(&mut self, kind: Type, value: Option<&Put>) {
        match kind {
            Type::Byte => {
                self.whole(value);
                self.bytes.truncate(self.bytes.len() - 3);
            }
            Type::Integer | Type::Choice => self.whole(value),
            Type::Float => {
                let number = match value {
                    None => 0.0,
                    Some(Put::Number(number)) => *number,
                    Some(Put::Whole(number)) => f64::from(*number),
                    other => panic!("{other:?}"),
                };
                self.bytes.extend(number.to_le_bytes());
            }
            Type::Text => self.text(words(value)),
            Type::WideText => {
                let letters: Vec<_> = words(value).encode_utf16().collect();
                self.count(letters.len());
                let bytes = letters.into_iter().flat_map(u16::to_le_bytes);
                self.bytes.extend(bytes);
            }
            Type::Bytes(count) => self.bytes.extend(vec![0; count]),
            Type::CountedBytes => self.bytes.extend([2, 0, 0, 0, 0xff, 0xff]),
            Type::Pointer(target) => self.pointer(target, value),
            Type::Object(class) => self.object(class, value),
            Type::Owned(_)
            | Type::Shared(_)
            | Type::OldShared(_)
            | Type::Property(_)
            | Type::Inner(_)
            | Type::List(_)
            | Type::Set(_)
            | Type::Map(_)
            | Type::MultiMap(_)
            | Type::PlainMap(_)
            | Type::Entry(_)
            | Type::Pair(_) => self.wrapper(kind, value),
        }
    }

    /// Whether a class is new; then it has a number from now on.
    fn register(&mut self, kind: Type) -> bool {
        let number = i16::try_from(self.classes.len()).unwrap();
        let is_new = !self.classes.contains_key(&kind);
        self.classes.entry(kind).or_insert(number);
        is_new
    }

    /// Writes the version of a class at its first use.
    fn info(&mut self, kind: Type, is_numbered: bool, version: u32) {
        let has_none = matches!(kind, Type::List(Type::Float) | Type::Set(Type::Integer));
        self.register(kind);
        if self.told.contains(&kind) || has_none {
            return;
        }
        self.told.push(kind);
        self.bytes.push(is_numbered.into());
        let version = version.to_le_bytes();
        let size = if self.edition.library > 7 { 4 } else { 1 };
        self.bytes.extend(&version[..size]);
    }

    fn pointer(&mut self, target: &'static ClassLayout, value: Option<&Put>) {
        if target.registration == Registration::First {
            self.register(Type::Object(target));
        }
        let Some(Put::Object(object)) = value else {
            return self.bytes.extend((-1_i16).to_le_bytes());
        };
        let own = object.0.0;
        let class = if own.is_a(target) { own } else { target };
        let is_new = self.register(Type::Object(class));
        self.bytes
            .extend(self.classes[&Type::Object(class)].to_le_bytes());
        if is_new {
            self.text(class.name);
        }
        self.object(class, value);
    }

    fn object(&mut self, class: &'static ClassLayout, value: Option<&Put>) {
        let version = self.edition.version(class);
        self.info(Type::Object(class), true, version);
        let object = match value {
            None => None,
            Some(Put::Object(object)) => Some(object),
            other => panic!("{class:?}: {other:?}"),
        };
        let next = self.number;
        let number = object.map_or(next, |object| {
            let place = Rc::as_ptr(&object.0).addr();
            *self.objects.entry((place, class.name)).or_insert(next)
        });
        self.bytes.extend(number.to_le_bytes());
        if number != next {
            return;
        }
        self.number += 1;
        for field in class.fields.iter().filter(|field| field.is_in(version)) {
            let value = match field.name {
                Some(Name::Base) => value,
                Some(name) => object.and_then(|object| object.field(name)),
                None => None,
            };
            for _again in 0..field.count {
                self.value(field.kind, value);
            }
        }
    }

    fn wrapper(&mut self, kind: Type, value: Option<&Put>) {
        let is_shared = matches!(kind, Type::Shared(_) | Type::OldShared(_));
        self.info(kind, false, is_shared.into());
        match kind {
            Type::Owned(target) | Type::Shared(target) | Type::OldShared(target) => {
                self.pointer(target, value);
            }
            Type::Property(of) | Type::Inner(of) => self.value(*of, value),
            Type::List(of) | Type::Set(of) => self.members(kind, *of, value),
            Type::Map(of) | Type::MultiMap(of) => self.members(kind, Type::Entry(of), value),
            Type::PlainMap(_) => self.members(kind, Type::Byte, None),
            Type::Entry(of) | Type::Pair(of) => {
                let halves = members(value);
                for (number, of) in of.iter().enumerate() {
                    self.value(*of, halves.get(number));
                }
            }
            Type::Byte
            | Type::Integer
            | Type::Choice
            | Type::Float
            | Type::Text
            | Type::WideText
            | Type::Bytes(_)
            | Type::CountedBytes
            | Type::Object(_)
            | Type::Pointer(_) => self.value(kind, value),
        }
    }

    fn members(&mut self, kind: Type, of: Type, value: Option<&Put>) {
        let members = members(value);
        self.count(members.len());
        if !kind.has_owned() && (kind != Type::List(&Type::Float) || self.edition.library <= 5) {
            self.bytes.extend([0; 4]);
        }
        for member in members {
            self.value(of, Some(member));
        }
    }
}

fn words(value: Option<&Put>) -> &str {
    match value {
        None => "",
        Some(Put::Text(text)) => text,
        other => panic!("{other:?}"),
    }
}

fn members(value: Option<&Put>) -> &[Put] {
    match value {
        None => &[],
        Some(Put::List(members)) => members,
        other => panic!("{other:?}"),
    }
}
