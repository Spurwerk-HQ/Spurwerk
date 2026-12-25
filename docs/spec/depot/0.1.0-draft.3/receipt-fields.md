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
Reject further JSON values. Use the same
[identifier rule](identifiers.md) as the read envelopes.

Only a new record or a split can supply an assigned identifier. Retain
that one validated value locally for [access review](write-receipts.md#record-access).
Drop it on any later error, including a repeated field or trailing input.
A file receipt still compares its ID to the expected location.

## Token limits before decoding

On 24 December 2026 the field tests exposed a missing limit before
deserialisation. Even a field that would eventually fail could make the
decoder buffer a long escaped string. Check the original bytes with a
non-allocating pass before constructing the decoder.

All permitted names and values here use ASCII. The longest possible
text is the 71-character DOCX media type. An identifier or digest has
at most 64 characters. Count one character for each literal, escaped
slash or ASCII Unicode escape. Reject unsupported escapes, incomplete
strings and text exceeding 71 characters. At most 426 encoded bytes
between quotes can therefore reach the decoder for one string. The
only number is the upload size. Even 50 MiB fits in eight decimal digits.

These are upper bounds for the common reader. The visitor still checks
the original bytes against the exact fields and values for the request.
The pass leaves whitespace and escapes unchanged. Keep it specific to
these two receipt shapes. Other bodies can contain arbitrary Unicode.
The four tests include deliberately oversized expected values to isolate
the reader from the caller's existing identifier and file checks.

Checked the [JSON grammar](https://www.rfc-editor.org/rfc/rfc8259#section-7)
and [unique names](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check closed sets of receipt fields against a known transfer or record change.

use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, Visitor};

use super::identifier::valid_id;
use super::wire;

const BODY_LIMIT: usize = 1 << 20;

// Receipt fields contain ASCII only. The longest value is the DOCX media type.
const TEXT_LIMIT: usize =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document".len();
const SIZE_DIGITS: usize = 8; // 50 MiB in decimal bytes.

fn within_budget(body: &[u8]) -> bool {
    if body.len() > BODY_LIMIT {
        return false;
    }
    let mut input = body.iter().copied().peekable();
    while let Some(byte) = input.next() {
        match byte {
            b'"' => {
                if !take_text(&mut input) {
                    return false;
                }
            }
            b'0'..=b'9' => {
                for _ in 1..SIZE_DIGITS {
                    if input.next_if(u8::is_ascii_digit).is_none() {
                        break;
                    }
                }
                if input.peek().is_some_and(u8::is_ascii_digit) {
                    return false;
                }
            }
            b' ' | b'\r' | b'\n' | b'\t' | b'{' | b'}' | b':' | b',' => {}
            _ => return false,
        }
    }
    true
}

fn take_text(input: &mut impl Iterator<Item = u8>) -> bool {
    for _ in 0..=TEXT_LIMIT {
        match input.next() {
            Some(b'"') => return true,
            Some(b'\\') => match input.next() {
                Some(b'/') => {}
                Some(b'u') => {
                    if input.next() != Some(b'0')
                        || input.next() != Some(b'0')
                        || !matches!(input.next(), Some(b'0'..=b'7'))
                        || !input.next().is_some_and(|byte| byte.is_ascii_hexdigit())
                    {
                        return false;
                    }
                }
                _ => return false,
            },
            Some(b' '..=b'~') => {}
            _ => return false,
        }
    }
    false
}

#[derive(Clone, Copy)]
pub(super) struct Context<'a> {
    pub(super) instance: &'a str,
    pub(super) inventory: &'a str,
    pub(super) generation: &'a str,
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
    Assigned(&'a mut Option<String>),
}

impl Visitor<'_> for Text<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("the expected text or an assigned identifier")
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<(), E> {
        match self {
            Text::Exact(expected) if value == expected => Ok(()),
            Text::Assigned(slot) if valid_id(value) => {
                *slot = Some(value.to_owned());
                Ok(())
            }
            Text::Exact(_) | Text::Assigned(_) => Err(E::custom("receipt mismatch")),
        }
    }
}

/// Requires a single complete JSON message within the inventory budget.
#[must_use]
pub(super) fn matches<const N: usize>(
    body: &[u8],
    expected: [(&'static str, Rule<'_>); N],
) -> bool {
    if !within_budget(body) {
        return false;
    }
    let mut decoder = serde_json::Deserializer::from_slice(body);
    decoder.deserialize_map(Fields(expected)).is_ok() && decoder.end().is_ok()
}

#[test]
fn the_longest_media_type_can_use_an_escape_for_every_character() {
    use std::fmt::Write as _;

    let media = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let mut text = String::new();
    for byte in media.bytes() {
        write!(text, "\\u{byte:04X}").unwrap();
    }
    for value in [text, media.replace('/', r"\/")] {
        let body = format!(r#"{{"mediaType":"{value}"}}"#);
        assert!(matches(body.as_bytes(), [("mediaType", exact(media))]));
    }
}

#[test]
fn even_an_exact_match_cannot_expand_the_text_budget() {
    for spelling in ["a", r"\u0061"] {
        for length in [71, 72, 100_000] {
            let text = "a".repeat(length);
            let value = spelling.repeat(length);
            let body = format!(r#"{{"record":"{value}"}}"#);
            assert_eq!(
                matches(body.as_bytes(), [("record", exact(&text))]),
                length == 71
            );
        }
    }
}

#[test]
fn only_the_byte_count_needs_digits_outside_strings() {
    for bytes in [52_428_800, 100_000_000] {
        let body = format!("{{\r\n\"size\"\t: {bytes}\n}}");
        assert_eq!(
            matches(body.as_bytes(), [("size", Rule::Bytes(bytes))]),
            bytes == 52_428_800
        );
    }
}

#[test]
fn the_budget_check_consumes_only_complete_ascii_escapes() {
    for text in [
        r#""a\"b""#,
        r#""\u1041""#,
        r#""\u0141""#,
        r#""\u004G""#,
        "\"\u{80}\"",
        r#""\u00x0""#,
        r#""\u0080""#,
        r#""\u006"#,
        r#""abc\"#,
    ] {
        assert!(!within_budget(text.as_bytes()));
    }
    for body in [r#"{"size":1e7}"#, r#"{"size":1.0}"#, r#"{"size":-1}"#] {
        assert!(!within_budget(body.as_bytes()));
    }
    assert!(within_budget(br#"{"size":12345678,"id":"\u0041\/A"}"#));
    assert!(!within_budget(br#"{"size":123456789,"id":"\u0041\/A"}"#));
}
```
