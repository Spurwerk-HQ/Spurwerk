// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the objects of a plan file. A binary archive numbers its classes in the order in which
//! it meets them, tells the version of each once, and writes an object that several pointers
//! lead to where the first of them stands.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportError;

use crate::byte_reader::ByteReader;
use crate::byte_reader::Read;
use crate::header;
use crate::header::Library;
use crate::schema::ClassLayout;
use crate::schema::NAMED;
use crate::schema::Name;
use crate::schema::Registration;
use crate::schema::Type;
use crate::schema::plan;
use crate::value::Node;
use crate::value::ObjectId;
use crate::value::Objects;
use crate::value::Value;

/// How deep objects may stand in each other.
const MOST_DEPTH: usize = 150;
/// How many objects a file may hold.
const MOST_OBJECTS: usize = 1_000_000;
/// The bytes of the longest name that a class can have.
const LONGEST_NAME: usize = 64;
/// The class number of a pointer that leads nowhere.
const NOWHERE: i16 = -1;

/// The objects of a file.
#[derive(Clone, Debug)]
pub(crate) struct Archive {
    objects: Objects,
    file: ObjectId,
}

impl Archive {
    /// The plan of the file.
    pub(crate) fn plan(&self) -> Option<Node<'_>> {
        self.objects.node(self.file)?.object(Name::Plan)
    }
}

/// Reads a file up to its last byte.
pub(crate) fn read(file: &[u8]) -> Read<Archive> {
    let (library, bytes) = header::read(file)?;
    let mut reader = Reader {
        library,
        bytes,
        classes: Vec::new(),
        numbers: BTreeMap::new(),
        objects: Objects::default(),
        shared: Vec::new(),
        depth: 0,
    };
    let Value::Object(file) = reader.value(Type::Object(&plan::FILE))? else {
        return Err(ImportError::Damaged);
    };
    header::end(reader.bytes)?;
    Ok(Archive {
        objects: reader.objects,
        file,
    })
}

/// What an archive says about a class where it meets it first.
#[derive(Clone, Copy, Debug)]
struct ClassInfo {
    tracking: Tracking,
    version: u32,
}

/// Whether the objects of a class have numbers so that pointers can lead to them again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tracking {
    Numbered,
    Plain,
}

struct Reader<'a> {
    library: Library,
    bytes: ByteReader<'a>,
    /// The classes by their numbers, each with what the archive says about it once that is read.
    classes: Vec<(Type, Option<ClassInfo>)>,
    numbers: BTreeMap<Type, usize>,
    objects: Objects,
    /// The objects that have numbers in the archive, by these numbers.
    shared: Vec<ObjectId>,
    depth: usize,
}

impl Reader<'_> {
    fn value(&mut self, kind: Type) -> Read<Value> {
        Ok(match kind {
            Type::Byte => Value::Whole(self.bytes.u8()?.into()),
            Type::Integer | Type::Choice => Value::Whole(self.bytes.i32()?),
            Type::Float => Value::Number(self.bytes.f64()?),
            Type::Text => Value::Text(self.bytes.text()?),
            Type::WideText => Value::Text(self.bytes.wide_text()?),
            Type::Bytes(count) => {
                self.bytes.bytes(count)?;
                Value::Nothing
            }
            Type::CountedBytes => {
                let count =
                    usize::try_from(self.bytes.i32()?).map_err(|_error| ImportError::Damaged)?;
                self.bytes.bytes(count)?;
                Value::Nothing
            }
            Type::Pointer(target) => self.pointer(target)?,
            Type::Object(_)
            | Type::Owned(_)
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
            | Type::Pair(_) => {
                let number = self.number(kind);
                self.instance(kind, number)?
            }
        })
    }

    /// The number of a class. A class that is new gets the next one.
    fn number(&mut self, kind: Type) -> usize {
        *self.numbers.entry(kind).or_insert_with(|| {
            self.classes.push((kind, None));
            self.classes.len() - 1
        })
    }

    fn pointer(&mut self, target: &'static ClassLayout) -> Read<Value> {
        if target.registration == Registration::First {
            self.number(Type::Object(target));
        }
        let number = self.bytes.i16()?;
        if number == NOWHERE {
            return Ok(Value::Nothing);
        }
        let number = usize::try_from(number).map_err(|_error| ImportError::Damaged)?;
        if number == self.classes.len() {
            let name = self.bytes.text()?;
            if name.len() > LONGEST_NAME {
                return Err(ImportError::Damaged);
            }
            let class = NAMED.iter().find(|class| class.name == name);
            let class = class.ok_or(ImportError::OtherVersion(name))?;
            if self.number(Type::Object(class)) != number {
                return Err(ImportError::Damaged);
            }
        }
        let kind = self.classes.get(number).ok_or(ImportError::Damaged)?.0;
        let is_target = matches!(kind, Type::Object(class) if class.is_a(target));
        if !is_target {
            return Err(ImportError::Damaged);
        }
        self.instance(kind, number)
    }

    /// Reads an object of a class, or the number of one that was read before.
    fn instance(&mut self, kind: Type, number: usize) -> Read<Value> {
        let info = self.info(kind, number)?;
        let Type::Object(class) = kind else {
            return self.nested(|reader| reader.wrapper(kind));
        };
        if info.tracking == Tracking::Numbered {
            let number =
                usize::try_from(self.bytes.u32()?).map_err(|_error| ImportError::Damaged)?;
            if let Some(known) = self.shared.get(number) {
                let is_same = self.objects.class(*known) == Some(class);
                return is_same
                    .then_some(Value::Object(*known))
                    .ok_or(ImportError::Damaged);
            }
            if number != self.shared.len() {
                return Err(ImportError::Damaged);
            }
        }
        if self.objects.len() >= MOST_OBJECTS {
            return Err(ImportError::TooLarge);
        }
        let id = self.objects.add(class);
        if info.tracking == Tracking::Numbered {
            self.shared.push(id);
        }
        self.nested(|reader| reader.fields(id, class, info.version))?;
        Ok(Value::Object(id))
    }

    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Read<T>) -> Read<T> {
        if self.depth >= MOST_DEPTH {
            return Err(ImportError::TooLarge);
        }
        self.depth += 1;
        let read = read(self);
        self.depth -= 1;
        read
    }

    fn info(&mut self, kind: Type, number: usize) -> Read<ClassInfo> {
        const NUMBERED: u8 = 1;
        if let Some((_, Some(info))) = self.classes.get(number) {
            return Ok(*info);
        }
        let info = if matches!(kind, Type::List(Type::Float) | Type::Set(Type::Integer)) {
            ClassInfo {
                tracking: Tracking::Plain,
                version: 0,
            }
        } else {
            let tracking = match self.bytes.u8()? {
                0 => Tracking::Plain,
                NUMBERED => Tracking::Numbered,
                _other => return Err(ImportError::Damaged),
            };
            let version = if self.library.has_short_versions() {
                self.bytes.u8()?.into()
            } else {
                self.bytes.u32()?
            };
            check(kind, tracking, version)?;
            ClassInfo { tracking, version }
        };
        if let Some((_, known)) = self.classes.get_mut(number) {
            *known = Some(info);
        }
        Ok(info)
    }

    fn fields(&mut self, id: ObjectId, class: &'static ClassLayout, version: u32) -> Read<()> {
        for field in class.fields.iter().filter(|field| field.is_in(version)) {
            for _again in 0..field.count {
                let value = self.value(field.kind)?;
                if let Some(name) = field.name {
                    self.objects.set(id, name, value);
                }
            }
        }
        Ok(())
    }

    fn wrapper(&mut self, kind: Type) -> Read<Value> {
        match kind {
            Type::Owned(target) | Type::Shared(target) | Type::OldShared(target) => {
                self.pointer(target)
            }
            Type::Property(of) | Type::Inner(of) => self.value(*of),
            Type::List(of) | Type::Set(of) => {
                let count = self.collection(kind)?;
                self.members(count, *of)
            }
            Type::Map(of) | Type::MultiMap(of) => {
                let count = self.collection(kind)?;
                self.members(count, Type::Entry(of))
            }
            Type::PlainMap(of) => {
                for _member in 0..self.collection(kind)? {
                    self.halves(of)?;
                }
                Ok(Value::Nothing)
            }
            Type::Entry(of) | Type::Pair(of) => self.halves(of),
            Type::Byte
            | Type::Integer
            | Type::Choice
            | Type::Float
            | Type::Text
            | Type::WideText
            | Type::Bytes(_)
            | Type::CountedBytes
            | Type::Object(_)
            | Type::Pointer(_) => self.value(kind),
        }
    }

    /// Reads the head of a collection: how many members it has and, in most, their version.
    fn collection(&mut self, kind: Type) -> Read<usize> {
        let count = self.bytes.count()?;
        if !kind.has_owned() && (kind != Type::List(&Type::Float) || self.library.is_early()) {
            self.bytes.u32()?;
        }
        Ok(count)
    }

    fn members(&mut self, count: usize, of: Type) -> Read<Value> {
        let mut members = Vec::new();
        for _member in 0..count {
            members.push(self.value(of)?);
        }
        Ok(Value::List(members))
    }

    fn halves(&mut self, of: &[Type; 2]) -> Read<Value> {
        let [first, second] = of;
        let first = self.value(*first)?;
        Ok(Value::List(vec![first, self.value(*second)?]))
    }
}

/// Refuses a version of a class that is not known.
fn check(kind: Type, tracking: Tracking, version: u32) -> Read<()> {
    /// The version of the wrappers that share an object.
    const SHARED: u32 = 1;
    let (name, is_known) = if let Type::Object(class) = kind {
        (class.name, class.versions.contains(&version))
    } else if tracking == Tracking::Numbered {
        return Err(ImportError::Damaged);
    } else if let Type::Shared(class) | Type::OldShared(class) = kind {
        (class.name, version == SHARED)
    } else {
        ("Collection", version == 0)
    };
    if is_known {
        return Ok(());
    }
    Err(ImportError::OtherVersion(format!("{name} {version}")))
}
