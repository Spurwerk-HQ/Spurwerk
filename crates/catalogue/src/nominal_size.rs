// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scales and gauges of the standards (R-LIB-3).
//!
//! The values are those of NEM 010, edition 2011, a standard of MOROP.

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

/// The gauges of model track in millimetres, each used by several scales.
const GAUGES: [f64; 13] = [
    4.5, 6.5, 9.0, 12.0, 16.5, 22.5, 32.0, 45.0, 64.0, 89.0, 127.0, 184.0, 260.0,
];

/// The names of the scales with the number behind the colon, from the smallest models up.
const SCALES: [(&str, f64); 12] = [
    ("Z", 220.0),
    ("N", 160.0),
    ("TT", 120.0),
    ("H0", 87.0),
    ("S", 64.0),
    ("0", 45.0),
    ("I", 32.0),
    ("II", 22.5),
    ("III", 16.0),
    ("V", 11.0),
    ("VII", 8.0),
    ("X", 5.5),
];

/// The place in [`GAUGES`] of standard gauge for the first scale; each larger one takes the next.
const FIRST_STANDARD_GAUGE: usize = 1;

/// A scale with the name that modellers use for it, such as H0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NominalSize {
    /// The place in [`SCALES`].
    index: usize,
}

/// Which gauge of the prototype the track stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// Standard and broad gauge, from 1250 mm.
    Standard,
    /// Narrow gauge from 850 mm, such as metre gauge.
    Metre,
    /// Narrow gauge from 650 mm.
    Narrow,
    /// Narrow gauge from 400 mm, such as industrial railways.
    Industrial,
    /// Narrow gauge from 300 mm, such as park railways.
    Park,
}

impl LineKind {
    /// Every kind, from the widest gauge down.
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Metre,
        Self::Narrow,
        Self::Industrial,
        Self::Park,
    ];

    /// The letter behind the name of the scale, as in H0m, or an empty text.
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Standard => "",
            Self::Metre => "m",
            Self::Narrow => "e",
            Self::Industrial => "i",
            Self::Park => "p",
        }
    }

    /// How many gauges the track is narrower than that of the standard gauge.
    const fn steps_down(self) -> usize {
        match self {
            Self::Standard => 0,
            Self::Metre => 1,
            Self::Narrow => 2,
            Self::Industrial => 3,
            Self::Park => 4,
        }
    }
}

impl NominalSize {
    /// Every nominal size, from the smallest models up.
    pub fn all() -> impl Iterator<Item = Self> + Clone {
        (0..SCALES.len()).map(|index| Self { index })
    }

    /// The nominal size of `scale`, if it has one.
    #[must_use]
    pub fn of(scale: Scale) -> Option<Self> {
        Self::all().find(|size| size.scale() == Some(scale))
    }

    /// The name, such as H0.
    #[must_use]
    pub fn name(self) -> &'static str {
        SCALES.get(self.index).map_or("", |(name, _)| name)
    }

    /// The scale.
    #[must_use]
    pub fn scale(self) -> Option<Scale> {
        let (_, ratio) = SCALES.get(self.index)?;
        Scale::new(*ratio)
    }

    /// The gauge of the model track for lines of `kind`, if the standard has one.
    #[must_use]
    pub fn gauge(self, kind: LineKind) -> Option<Length> {
        let standard = self.index + FIRST_STANDARD_GAUGE;
        let place = standard.checked_sub(kind.steps_down())?;
        GAUGES.get(place).copied().map(Length::from_millimetres)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gauges_are_those_of_the_standard() {
        let gauge = |name: &str, kind| {
            let size = NominalSize::all().find(|size| size.name() == name).unwrap();
            size.gauge(kind).map(Length::millimetres)
        };
        for (name, kind, expected) in [
            ("Z", LineKind::Standard, Some(6.5)),
            ("Z", LineKind::Metre, Some(4.5)),
            ("Z", LineKind::Narrow, None),
            ("N", LineKind::Standard, Some(9.0)),
            ("H0", LineKind::Standard, Some(16.5)),
            ("H0", LineKind::Metre, Some(12.0)),
            ("H0", LineKind::Narrow, Some(9.0)),
            ("H0", LineKind::Park, Some(4.5)),
            ("0", LineKind::Metre, Some(22.5)),
            ("II", LineKind::Metre, Some(45.0)),
            ("X", LineKind::Standard, Some(260.0)),
            ("X", LineKind::Park, Some(64.0)),
        ] {
            assert_eq!(gauge(name, kind), expected, "{name}{}", kind.suffix());
        }
    }

    #[test]
    fn a_scale_is_found_by_its_ratio() {
        let name = |ratio| NominalSize::of(Scale::new(ratio).unwrap()).map(NominalSize::name);
        assert_eq!(name(87.0), Some("H0"));
        assert_eq!(name(76.0), None);
    }
}
