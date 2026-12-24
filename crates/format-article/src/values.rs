// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values that articles and Projects are made of.

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de;
use serde::ser;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::TrackSystemId;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::invalid::Invalid;

/// The longest text in characters.
pub const LONGEST_TEXT: usize = 10_000;

/// A finite number; JSON has no others.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Number(pub f64);

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !self.0.is_finite() {
            return Err(ser::Error::custom("not a finite number"));
        }
        serializer.serialize_f64(self.0)
    }
}

impl From<Length> for Number {
    fn from(length: Length) -> Self {
        Self(length.millimetres())
    }
}

impl Number {
    /// The length of so many millimetres.
    #[must_use]
    pub const fn length(self) -> Length {
        Length::from_millimetres(self.0)
    }
}

/// Ten digits after the point, more than any source gives.
const DIGITS: f64 = 1e10;

/// An angle in degrees.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Degrees(Number);

impl From<Angle> for Degrees {
    /// The number that a person would write if it reads back as the same angle, otherwise one next
    /// to the computed one that does.
    fn from(angle: Angle) -> Self {
        let computed = angle.degrees();
        let rounded = (computed * DIGITS).round() / DIGITS;
        let near = [rounded, computed, computed.next_up(), computed.next_down()];
        let same = |degrees: &f64| Angle::from_degrees(*degrees) == angle;
        Self(Number(near.into_iter().find(same).unwrap_or(computed)))
    }
}

impl Degrees {
    /// The angle.
    #[must_use]
    pub const fn angle(self) -> Angle {
        Angle::from_degrees(self.0.0)
    }
}

/// A text of at most 10,000 characters.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transparent))]
pub struct Text(#[cfg_attr(feature = "schema", schemars(length(max = "LONGEST_TEXT")))] pub String);

fn is_short(text: &str) -> bool {
    text.len() <= LONGEST_TEXT || text.chars().count() <= LONGEST_TEXT
}

impl Serialize for Text {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !is_short(&self.0) {
            return Err(ser::Error::custom("a text is too long"));
        }
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if is_short(&text) {
            Ok(Self(text))
        } else {
            Err(de::Error::custom("a text is too long"))
        }
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// A UUID as RFC 9562 §4 writes it, in lower-case letters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Uuid(
    #[cfg_attr(
        feature = "schema",
        schemars(regex(
            pattern = "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
        ))
    )]
    String,
);

impl From<ArticleId> for Uuid {
    fn from(id: ArticleId) -> Self {
        Self(id.to_string())
    }
}

impl From<DataSetId> for Uuid {
    fn from(id: DataSetId) -> Self {
        Self(id.to_string())
    }
}

impl From<TrackSystemId> for Uuid {
    fn from(id: TrackSystemId) -> Self {
        Self(id.to_string())
    }
}

impl TryFrom<Uuid> for TrackSystemId {
    type Error = Invalid;

    fn try_from(uuid: Uuid) -> Result<Self, Invalid> {
        uuid.0.parse().or(Err(Invalid))
    }
}

impl TryFrom<Uuid> for DataSetId {
    type Error = Invalid;

    fn try_from(uuid: Uuid) -> Result<Self, Invalid> {
        uuid.0.parse().or(Err(Invalid))
    }
}

impl TryFrom<Uuid> for ArticleId {
    type Error = Invalid;

    fn try_from(uuid: Uuid) -> Result<Self, Invalid> {
        uuid.0.parse().or(Err(Invalid))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn an_angle_that_was_read_is_written_as_the_same_angle(degrees in -720.0..720.0) {
            let read = Degrees(Number(degrees)).angle();
            prop_assert_eq!(Degrees::from(read).angle(), read);
        }

        #[test]
        fn any_angle_changes_at_most_in_its_last_digit(radians in -7.0..7.0_f64) {
            let written = Degrees::from(Angle::from_radians(radians)).angle();
            prop_assert!((written.radians() - radians).abs() <= 2.0 * f64::EPSILON * radians.abs());
            prop_assert_eq!(Degrees::from(written).angle(), written);
        }
    }

    #[test]
    fn whole_degrees_stay_whole() {
        for degrees in [0.0, 7.5, 30.0, 45.0, 90.0, 180.0] {
            assert_eq!(
                Degrees::from(Angle::from_degrees(degrees)),
                Degrees(Number(degrees))
            );
        }
    }

    #[test]
    fn a_long_text_is_refused() {
        let json = |length: usize| format!("\"{}\"", "ä".repeat(length));
        assert!(serde_json::from_str::<Text>(&json(LONGEST_TEXT)).is_ok());
        assert!(serde_json::from_str::<Text>(&json(LONGEST_TEXT + 1)).is_err());
    }
}
