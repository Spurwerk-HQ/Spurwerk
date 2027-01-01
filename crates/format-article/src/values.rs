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
#[cfg(feature = "schema")]
use spwk_geometry::api::FARTHEST;
use spwk_geometry::api::is_distance;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::is_storable_text;

use crate::invalid::Invalid;

const TOO_FAR: &str = "a coordinate or length is beyond 10,000,000 mm";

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

/// A coordinate or a length in millimetres, at most 10,000,000 from zero.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transparent))]
pub struct Millimetres(
    #[cfg_attr(
        feature = "schema",
        schemars(
            with = "f64",
            range(min = "-FARTHEST.millimetres()", max = "FARTHEST.millimetres()")
        )
    )]
    Length,
);

impl Serialize for Millimetres {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !is_distance(self.0) {
            return Err(ser::Error::custom(TOO_FAR));
        }
        serializer.serialize_f64(self.0.millimetres())
    }
}

impl<'de> Deserialize<'de> for Millimetres {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let length = Length::from_millimetres(f64::deserialize(deserializer)?);
        if is_distance(length) {
            Ok(Self(length))
        } else {
            Err(de::Error::custom(TOO_FAR))
        }
    }
}

impl From<Length> for Millimetres {
    fn from(length: Length) -> Self {
        Self(length)
    }
}

impl Millimetres {
    /// The length.
    #[must_use]
    pub const fn length(self) -> Length {
        self.0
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

const NOT_STORABLE: &str = "a text is too long or holds characters that disguise it";

/// A text of at most 10,000 characters: no control characters but tabs and line breaks, no U+2028 and
/// U+2029, and none with the Unicode property `Bidi_Control`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transparent))]
pub struct Text(
    #[cfg_attr(
        feature = "schema",
        schemars(length(max = "spwk_shared_kernel::api::LONGEST_TEXT"))
    )]
    pub String,
);

impl Serialize for Text {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !is_storable_text(&self.0) {
            return Err(ser::Error::custom(NOT_STORABLE));
        }
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if is_storable_text(&text) {
            Ok(Self(text))
        } else {
            Err(de::Error::custom(NOT_STORABLE))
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
    use spwk_shared_kernel::api::LONGEST_TEXT;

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
    fn a_length_stays_within_reach() {
        for (json, is_read) in [
            ("1e7", true),
            ("-10000000", true),
            ("10000000.1", false),
            ("-1e160", false),
        ] {
            let read = serde_json::from_str::<Millimetres>(json);
            assert_eq!(read.is_ok(), is_read, "{json}");
        }
        for length in [1.1e7, f64::NAN] {
            let length = Millimetres::from(Length::from_millimetres(length));
            assert!(serde_json::to_string(&length).is_err());
        }
    }

    #[test]
    fn a_long_text_is_refused() {
        let json = |length: usize| format!("\"{}\"", "ä".repeat(length));
        assert!(serde_json::from_str::<Text>(&json(LONGEST_TEXT)).is_ok());
        assert!(serde_json::from_str::<Text>(&json(LONGEST_TEXT + 1)).is_err());
    }
}
