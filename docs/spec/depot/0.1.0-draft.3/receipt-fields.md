# Shared receipt fields in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Receipt schema](exchange.json) · [Operation responses](openapi.json)

## Scope

[Record changes](raw-receipts.md) and [completed transfers](raw-uploads.md)
select their required fields before reading any reply. Consume each name
exactly once after JSON unescaping, in any order. Only the context can
contain another map. The one MiB budget includes trailing whitespace.
Decoding uses bounded field slots and may allocate scratch space for
escaped text. Reject further JSON values.

Checked [RFC 7493 §2.3](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check closed sets of receipt fields against a known transfer or record change.

use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, Visitor};

use crate::wire;

const BODY_LIMIT: usize = 1 << 20;
const MAX_ID_BYTES: usize = 64;

#[derive(Clone, Copy)]
pub(super) struct Context<'a> {
    pub(super) instance: &'a str,
    pub(super) inventory: &'a str,
    pub(super) generation: &'a str,
}

pub(super) fn valid_id(id: &str) -> bool {
    (1..=MAX_ID_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(super) enum Rule<'a> {
    Text(Text<'a>),
    Context(Context<'a>),
    Bytes(u64),
}

pub(super) fn exact(value: &str) -> Rule<'_> {
    Rule::Text(Text::Exact(value))
}

struct Fields<'a, const N: usize>([(&'static str, Rule<'a>); N]);

impl<'de, const N: usize> Visitor<'de> for Fields<'_, N> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one complete receipt or context")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
        let mut missing = self.0.map(Some);
        for _ in 0..N {
            let Some(rule) = map.next_key_seed(Member(&mut missing))? else {
                return Err(Error::custom("incomplete receipt"));
            };
            map.next_value_seed(rule)?;
        }
        map.next_key_seed(wire::Excess)?;
        Ok(())
    }
}

struct Member<'a, 'b>(&'a mut [Option<(&'static str, Rule<'b>)>]);

impl<'de, 'b> DeserializeSeed<'de> for Member<'_, 'b> {
    type Value = Rule<'b>;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<Self::Value, D::Error> {
        decoder.deserialize_str(self)
    }
}

impl<'b> Visitor<'_> for Member<'_, 'b> {
    type Value = Rule<'b>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one outstanding field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Self::Value, E> {
        self.0
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|(key, _)| *key == name))
            .and_then(Option::take)
            .map(|(_, rule)| rule)
            .ok_or_else(|| E::custom("unknown or repeated receipt field"))
    }
}

impl<'de> DeserializeSeed<'de> for Rule<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<(), D::Error> {
        match self {
            Rule::Context(pending) => decoder.deserialize_map(Fields([
                ("version", exact("0.1.0-draft.3")),
                ("instance", exact(pending.instance)),
                ("inventory", exact(pending.inventory)),
                ("generation", exact(pending.generation)),
            ])),
            Rule::Bytes(expected) => {
                let actual = <u64 as serde_core::Deserialize>::deserialize(decoder)?;
                if actual != expected {
                    return Err(Error::custom("file length mismatch"));
                }
                Ok(())
            }
            Rule::Text(rule) => decoder.deserialize_str(rule),
        }
    }
}

pub(super) enum Text<'a> {
    Exact(&'a str),
    Assigned(Option<&'a str>),
}

impl Visitor<'_> for Text<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("the expected text or an assigned identifier")
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<(), E> {
        let matches = match self {
            Text::Exact(expected) => expected == value,
            Text::Assigned(previous) => previous != Some(value) && valid_id(value),
        };
        if matches {
            Ok(())
        } else {
            Err(Error::custom("receipt mismatch"))
        }
    }
}

/// Requires a single complete JSON message within the inventory budget.
pub(super) fn matches<const N: usize>(
    body: &[u8],
    expected: [(&'static str, Rule<'_>); N],
) -> bool {
    if body.len() > BODY_LIMIT {
        return false;
    }
    let mut decoder = serde_json::Deserializer::from_slice(body);
    decoder.deserialize_map(Fields(expected)).is_ok() && decoder.end().is_ok()
}
```
