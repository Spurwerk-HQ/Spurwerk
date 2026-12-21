// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Flat JSON responses checked before applying the decoded device profile.

use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, Visitor};

use crate::authorisation::{self, Shape, Value};
use crate::wire;

#[derive(Clone, Copy)]
pub(super) enum Expected {
    Challenge,
    Issued,
    Failure,
}

#[derive(Debug)]
pub(super) enum Refusal {
    Size,
    Envelope,
    Fields,
}

impl Expected {
    fn shape(self) -> Shape {
        match self {
            Self::Challenge => Shape::Challenge,
            Self::Issued => Shape::Issued,
            Self::Failure => Shape::Failure,
        }
    }
}

pub(super) fn check(expected: Expected, bytes: &[u8]) -> Result<(), Refusal> {
    if bytes.len() > authorisation::MAX_BODY_BYTES {
        return Err(Refusal::Size);
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    let Ok(fields) = decoder.deserialize_map(Reply) else {
        return Err(Refusal::Envelope);
    };
    if decoder.end().is_err() {
        return Err(Refusal::Envelope);
    }
    let pairs = fields
        .iter()
        .map(|(name, scalar)| (name.as_str(), scalar.borrowed()))
        .collect::<Vec<_>>();
    if expected.shape().accepts(&pairs, bytes.len()) {
        Ok(())
    } else {
        Err(Refusal::Fields)
    }
}

enum Scalar {
    Text(String),
    Seconds(u64),
}

impl Scalar {
    fn borrowed(&self) -> Value<'_> {
        match self {
            Self::Text(text) => Value::Text(text),
            Self::Seconds(seconds) => Value::Seconds(*seconds),
        }
    }
}

struct Reply;

impl<'de> Visitor<'de> for Reply {
    type Value = Vec<(String, Scalar)>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one flat device reply")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut fields = Vec::with_capacity(authorisation::MAX_FIELDS);
        for _ in 0..authorisation::MAX_FIELDS {
            let Some(name) = map.next_key_seed(Member)? else {
                return Ok(fields);
            };
            if fields.iter().any(|(seen, _)| seen == &name) {
                return Err(Error::custom("duplicate device field"));
            }
            fields.push((name, map.next_value_seed(Atom)?));
        }
        map.next_key_seed(wire::Excess)?;
        Ok(fields)
    }
}

struct Member;

impl<'de> DeserializeSeed<'de> for Member {
    type Value = String;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<String, D::Error> {
        decoder.deserialize_str(self)
    }
}

impl Visitor<'_> for Member {
    type Value = String;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a short device field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<String, E> {
        const LONGEST_NAME: usize = "verification_uri".len();
        if name.len() > LONGEST_NAME {
            return Err(E::custom("device field name too long"));
        }
        wire::text(name)?;
        Ok(name.to_owned())
    }
}

struct Atom;

impl<'de> DeserializeSeed<'de> for Atom {
    type Value = Scalar;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<Scalar, D::Error> {
        decoder.deserialize_any(self)
    }
}

impl Visitor<'_> for Atom {
    type Value = Scalar;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a bounded string or whole seconds")
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Scalar, E> {
        if text.len() > authorisation::MAX_OPAQUE {
            return Err(E::custom("device field value too long"));
        }
        wire::text(text)?;
        Ok(Scalar::Text(text.to_owned()))
    }

    fn visit_u64<E: Error>(self, number: u64) -> Result<Scalar, E> {
        Ok(Scalar::Seconds(number))
    }
}
