// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded traversal of synthetic JSON before selecting any fields.

use std::collections::BTreeSet;
use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};

pub(super) const BODY_LIMIT: usize = 1 << 20;
const DEPTH_LIMIT: u8 = 16;
// Widest draft.2 containers in exchange.json: view and tech.functions.
const MEMBER_LIMIT: usize = 26;
const ITEM_LIMIT: usize = 128;

pub(super) fn check(body: &[u8]) -> serde_json::Result<()> {
    if body.len() > BODY_LIMIT {
        return Err(Error::custom("body exceeds one mebibyte"));
    }
    let mut decoder = serde_json::Deserializer::from_slice(body);
    Value {
        remaining: DEPTH_LIMIT,
    }
    .deserialize(&mut decoder)?;
    decoder.end()
}

pub(super) fn text<E: Error>(value: &str) -> Result<(), E> {
    for scalar in value.chars() {
        let code = u32::from(scalar);
        if (0xfdd0..=0xfdef).contains(&code) || (code & 0xffff) >= 0xfffe {
            return Err(E::custom("noncharacter"));
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Value {
    remaining: u8,
}

impl Value {
    fn child<E: Error>(self) -> Result<Self, E> {
        self.remaining
            .checked_sub(1)
            .map(|remaining| Self { remaining })
            .ok_or_else(|| E::custom("container depth exceeded"))
    }
}

impl<'de> DeserializeSeed<'de> for Value {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<(), D::Error> {
        decoder.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Value {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one bounded JSON value")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
        let child = self.child()?;
        let mut names = BTreeSet::new();
        for _ in 0..MEMBER_LIMIT {
            let Some(name) = map.next_key::<String>()? else {
                return Ok(());
            };
            text(&name)?;
            if !names.insert(name) {
                return Err(Error::custom("duplicate member name"));
            }
            map.next_value_seed(child)?;
        }
        map.next_key_seed(Excess).map(|_| ())
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut sequence: S) -> Result<(), S::Error> {
        let child = self.child()?;
        for _ in 0..ITEM_LIMIT {
            if sequence.next_element_seed(child)?.is_none() {
                return Ok(());
            }
        }
        sequence.next_element_seed(Excess).map(|_| ())
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<(), E> {
        text(value)
    }

    fn visit_bool<E: Error>(self, _: bool) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E: Error>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_i64<E: Error>(self, _: i64) -> Result<(), E> {
        Ok(())
    }

    fn visit_u64<E: Error>(self, _: u64) -> Result<(), E> {
        Ok(())
    }

    fn visit_f64<E: Error>(self, number: f64) -> Result<(), E> {
        if number.is_finite() {
            Ok(())
        } else {
            Err(Error::custom("non-finite number"))
        }
    }
}

/// Stops before decoding the first key or element beyond the count limit.
pub(super) struct Excess;

impl<'de> DeserializeSeed<'de> for Excess {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, _: D) -> Result<(), D::Error> {
        Err(Error::custom("container count exceeded"))
    }
}
