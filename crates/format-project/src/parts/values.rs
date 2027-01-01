// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values that all parts are made of.

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de;
use serde::ser;
use spwk_catalogue::api::ArticleId;
#[cfg(test)]
use spwk_geometry::api::FARTHEST;
use spwk_geometry::api::is_distance;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::limits;
use crate::parts::Invalid;

const TOO_FAR: &str = "a coordinate or length is beyond 10,000,000 mm";

/// A finite number; JSON has no others.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub(crate) struct Number(pub(crate) f64);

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
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(transparent))]
pub(crate) struct Millimetres(
    #[cfg_attr(
        test,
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
    pub(crate) const fn length(self) -> Length {
        self.0
    }
}

impl From<Angle> for Number {
    fn from(angle: Angle) -> Self {
        Self(angle.radians())
    }
}

impl Number {
    /// The angle of so many radians.
    pub(crate) const fn angle(self) -> Angle {
        Angle::from_radians(self.0)
    }
}

/// A text of at most 10,000 characters.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(transparent))]
pub(crate) struct Text(#[cfg_attr(test, schemars(length(max = "limits::TEXT")))] pub(crate) String);

fn is_short(text: &str) -> bool {
    text.len() <= limits::TEXT || text.chars().count() <= limits::TEXT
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

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// The ID of an object of the Project, from 1 to 2^53 - 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub(crate) struct Id(
    #[cfg_attr(test, schemars(range(min = 1, max = 9_007_199_254_740_991_u64)))] u64,
);

impl From<ObjectId> for Id {
    fn from(id: ObjectId) -> Self {
        Self(id.number())
    }
}

impl TryFrom<Id> for ObjectId {
    type Error = Invalid;

    fn try_from(id: Id) -> Result<Self, Invalid> {
        Self::new(id.0).ok_or(Invalid)
    }
}

/// A UUID as RFC 9562 §4 writes it, in lower-case letters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub(crate) struct Uuid(
    #[cfg_attr(
        test,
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

impl TryFrom<Uuid> for ArticleId {
    type Error = Invalid;

    fn try_from(uuid: Uuid) -> Result<Self, Invalid> {
        uuid.0.parse().or(Err(Invalid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
