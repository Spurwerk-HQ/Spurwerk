// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scales and gauges of the standards (R-LIB-3).
//!
//! The scales and gauges are those of NEM 010, edition 2011, the distances of tracks those of NEM 112,
//! edition 2024, and the shifts of easements those of NEM 113, edition 2016, standards of MOROP.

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

/// The least distance between the centres of straight standard-gauge tracks in millimetres, on open
/// line and in stations, for the scales from the first on.
const TRACK_DISTANCES: [(f64, f64); 8] = [
    (19.0, 21.0),
    (25.0, 28.0),
    (34.0, 38.0),
    (46.0, 52.0),
    (63.0, 71.0),
    (89.0, 103.0),
    (125.0, 141.0),
    (178.0, 200.0),
];

/// The gauges in millimetres, each with how far an easement shifts the straight from the circle.
const EASEMENT_SHIFTS: [(f64, f64); 8] = [
    (6.5, 3.0),
    (9.0, 4.0),
    (12.0, 6.0),
    (16.5, 9.0),
    (22.5, 13.0),
    (32.0, 18.0),
    (45.0, 25.0),
    (64.0, 36.0),
];

/// How far a gauge may differ from that of a standard and still take its values, as a share.
const GAUGE_TOLERANCE: f64 = 0.1;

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

/// Where parallel tracks lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackPlace {
    /// Between stations.
    OpenLine,
    /// In a station, where people and signals stand between the tracks.
    Station,
}

/// How far an easement of usual length shifts a straight away from the circle that it leads to, for
/// track of `gauge`; `None` where the standard gives no value.
#[must_use]
pub fn easement_shift(gauge: Length) -> Option<Length> {
    let gauge = gauge.millimetres();
    let known = EASEMENT_SHIFTS.iter();
    let nearest = known
        .min_by(|(left, _), (right, _)| (left - gauge).abs().total_cmp(&(right - gauge).abs()));
    let (known, shift) = nearest?;
    let is_near = (known - gauge).abs() <= known * GAUGE_TOLERANCE;
    is_near.then_some(Length::from_millimetres(*shift))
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

    /// The least distance between the centres of straight standard-gauge tracks.
    #[must_use]
    pub fn track_distance(self, place: TrackPlace) -> Option<Length> {
        let (line, station) = TRACK_DISTANCES.get(self.index)?;
        Some(Length::from_millimetres(match place {
            TrackPlace::OpenLine => *line,
            TrackPlace::Station => *station,
        }))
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
    fn distances_and_shifts_are_those_of_the_standards() {
        let size = |name: &str| NominalSize::all().find(|size| size.name() == name).unwrap();
        let mm = Length::from_millimetres;
        let line = TrackPlace::OpenLine;
        assert_eq!(size("H0").track_distance(line), Some(mm(46.0)));
        assert_eq!(
            size("II").track_distance(TrackPlace::Station),
            Some(mm(200.0))
        );
        assert_eq!(size("V").track_distance(line), None);
        for (gauge, shift) in [
            (16.5, Some(9.0)),
            (16.0, Some(9.0)),
            (20.0, None),
            (6.5, Some(3.0)),
        ] {
            assert_eq!(easement_shift(mm(gauge)), shift.map(mm), "{gauge}");
        }
    }

    #[test]
    fn a_scale_is_found_by_its_ratio() {
        let name = |ratio| NominalSize::of(Scale::new(ratio).unwrap()).map(NominalSize::name);
        assert_eq!(name(87.0), Some("H0"));
        assert_eq!(name(76.0), None);
    }
}
