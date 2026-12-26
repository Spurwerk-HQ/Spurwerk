// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scales and gauges of the standards (R-LIB-3).

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::nmra_track::gauges;
use crate::nmra_track::track_distances;
use crate::standard::LineKind;
use crate::standard::Standard;
use crate::standard::StandardGauge;
use crate::standard::TrackDistance;
use crate::standard::TrackUse;

/// The gauges of NEM 010 in millimetres, each used by several scales.
const GAUGES: [f64; 13] = [
    4.5, 6.5, 9.0, 12.0, 16.5, 22.5, 32.0, 45.0, 64.0, 89.0, 127.0, 184.0, 260.0,
];

/// The scales from the smallest models up.
const SCALES: [NamedScale; 19] = [
    NamedScale::of_nem("Z", 220.0, 1).with_distances(19.0, 21.0),
    NamedScale::of_nem("N", 160.0, 2).with_distances(25.0, 28.0),
    NamedScale::of_nem("TT", 120.0, 3).with_distances(34.0, 38.0),
    NamedScale::of_nmra("HO", 87.1),
    NamedScale::of_nem("H0", 87.0, 4).with_distances(46.0, 52.0),
    NamedScale::of_nmra("OO", 76.2),
    NamedScale::of_nem("S", 64.0, 5).with_distances(63.0, 71.0),
    NamedScale::of_nmra("O", 48.0),
    NamedScale::of_nem("0", 45.0, 6).with_distances(89.0, 103.0),
    NamedScale::of_nem("I", 32.0, 7).with_distances(125.0, 141.0),
    NamedScale::of_nmra("LS", 29.0),
    NamedScale::of_nmra("LS", 24.0),
    NamedScale::of_nem("II", 22.5, 8).with_distances(178.0, 200.0),
    NamedScale::of_nmra("F", 20.3),
    NamedScale::of_nem("III", 16.0, 9),
    NamedScale::of_nmra("1\"", 12.0),
    NamedScale::of_nem("V", 11.0, 10),
    NamedScale::of_nem("VII", 8.0, 11),
    NamedScale::of_nem("X", 5.5, 12),
];

/// The gauges in millimetres, each with how far an easement of NEM 113 shifts the straight from the
/// circle.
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

/// A scale with its name and the values that belong to it alone.
#[derive(Clone, Copy, Debug)]
struct NamedScale {
    name: &'static str,
    /// The number behind the colon.
    ratio: f64,
    /// The place in [`GAUGES`] of standard gauge, if NEM 010 has the scale. Each group of narrow
    /// gauges takes the next smaller one.
    standard_gauge: Option<usize>,
    /// The least distances of NEM 112 between the centres of straight tracks in millimetres, on
    /// open line and in stations.
    distances: Option<[f64; 2]>,
}

/// A scale with the name that modellers use for it, such as H0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NominalSize {
    /// The place in [`SCALES`].
    index: usize,
}

/// How far an easement of usual length shifts a straight away from the circle that it leads to.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct EasementShift {
    /// The shift.
    pub shift: Length,
    /// Where the value comes from.
    pub standard: Standard,
}

impl EasementShift {
    /// The shift for track of `gauge`; `None` where the standard gives no value.
    #[must_use]
    pub fn of(gauge: Length) -> Option<Self> {
        let gauge = gauge.millimetres();
        let known = EASEMENT_SHIFTS.iter();
        let nearest = known
            .min_by(|(left, _), (right, _)| (left - gauge).abs().total_cmp(&(right - gauge).abs()));
        let (known, shift) = nearest?;
        let is_near = (known - gauge).abs() <= known * GAUGE_TOLERANCE;
        is_near.then_some(Self {
            shift: Length::from_millimetres(*shift),
            standard: Standard::NEM_113,
        })
    }
}

impl NamedScale {
    const fn of_nem(name: &'static str, ratio: f64, standard_gauge: usize) -> Self {
        Self {
            name,
            ratio,
            standard_gauge: Some(standard_gauge),
            distances: None,
        }
    }

    const fn of_nmra(name: &'static str, ratio: f64) -> Self {
        Self {
            name,
            ratio,
            standard_gauge: None,
            distances: None,
        }
    }

    const fn with_distances(self, open_line: f64, station: f64) -> Self {
        Self {
            distances: Some([open_line, station]),
            ..self
        }
    }

    /// The gauges of NEM 010, from the widest down.
    fn nem_gauges(self) -> impl Iterator<Item = StandardGauge> {
        let lines = [
            (LineKind::Standard, ""),
            (LineKind::Metre, "m"),
            (LineKind::Narrow, "e"),
            (LineKind::Industrial, "i"),
            (LineKind::Park, "p"),
        ];
        let places = self.standard_gauge.into_iter();
        let places = places.flat_map(|standard| (0..=standard).rev());
        lines
            .into_iter()
            .zip(places)
            .filter_map(move |((line, suffix), place)| {
                Some(StandardGauge {
                    name: format!("{}{suffix}", self.name),
                    line,
                    gauge: Length::from_millimetres(*GAUGES.get(place)?),
                    standard: Standard::NEM_010,
                })
            })
    }

    fn nem_distances(self) -> impl Iterator<Item = TrackDistance> {
        let uses = [TrackUse::OpenLine, TrackUse::Station];
        let distances = self.distances.into_iter().flatten();
        uses.into_iter()
            .zip(distances)
            .map(|(track_use, distance)| TrackDistance {
                track_use,
                distance: Length::from_millimetres(distance),
                standard: Standard::NEM_112,
            })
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
        self.values().map_or("", |scale| scale.name)
    }

    /// The scale.
    #[must_use]
    pub fn scale(self) -> Option<Scale> {
        Scale::new(self.values()?.ratio)
    }

    /// Whether only an American standard has the scale. The names of such scales may look like
    /// others, as HO and H0, so the ratio has to stand with them.
    #[must_use]
    pub fn is_american(self) -> bool {
        self.values()
            .is_some_and(|scale| scale.standard_gauge.is_none())
    }

    /// The gauges of every standard that has the scale; the first is the usual one.
    #[must_use]
    pub fn gauges(self) -> Vec<StandardGauge> {
        let Some(values) = self.values() else {
            return Vec::new();
        };
        values.nem_gauges().chain(gauges(values.ratio)).collect()
    }

    /// The least distances between straight tracks by every standard; the first is the usual one.
    #[must_use]
    pub fn track_distances(self) -> Vec<TrackDistance> {
        let Some(values) = self.values() else {
            return Vec::new();
        };
        let american = track_distances(values.ratio);
        values.nem_distances().chain(american).collect()
    }

    fn values(self) -> Option<NamedScale> {
        SCALES.get(self.index).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(name: &str) -> NominalSize {
        NominalSize::all().find(|size| size.name() == name).unwrap()
    }

    fn gauge(size_name: &str, name: &str, standard: Standard) -> Option<f64> {
        let gauges = size(size_name).gauges();
        let gauge = gauges
            .iter()
            .find(|one| one.name == name && one.standard == standard);
        gauge.map(|one| (one.gauge.millimetres() * 100.0).round() / 100.0)
    }

    #[test]
    fn the_gauges_of_europe_are_those_of_the_standard() {
        for (size, name, expected) in [
            ("Z", "Z", Some(6.5)),
            ("Z", "Zm", Some(4.5)),
            ("Z", "Ze", None),
            ("N", "N", Some(9.0)),
            ("H0", "H0", Some(16.5)),
            ("H0", "H0m", Some(12.0)),
            ("H0", "H0e", Some(9.0)),
            ("H0", "H0p", Some(4.5)),
            ("0", "0m", Some(22.5)),
            ("II", "IIm", Some(45.0)),
            ("X", "X", Some(260.0)),
            ("X", "Xp", Some(64.0)),
        ] {
            assert_eq!(gauge(size, name, Standard::NEM_010), expected, "{name}");
        }
    }

    #[test]
    fn where_two_standards_differ_both_values_are_kept_and_named() {
        assert_eq!(gauge("N", "N", Standard::NEM_010), Some(9.0));
        assert_eq!(gauge("N", "N", Standard::NMRA_S_3_2), Some(9.02));
        assert_eq!(gauge("N", "Nn3", Standard::NMRA_S_3_2), Some(6.55));
        assert_eq!(gauge("HO", "HO", Standard::NMRA_S_3_2), Some(16.54));
        assert_eq!(gauge("HO", "HO", Standard::NEM_010), None);
        let distances = size("N").track_distances();
        let known: Vec<_> = distances
            .iter()
            .map(|one| {
                (
                    one.track_use,
                    one.distance.millimetres().round(),
                    one.standard,
                )
            })
            .collect();
        let (nem, nmra) = (Standard::NEM_112, Standard::NMRA_RP_7_1);
        assert_eq!(
            known,
            [
                (TrackUse::OpenLine, 25.0, nem),
                (TrackUse::Station, 28.0, nem),
                (TrackUse::Since1969, 27.0, nmra),
                (TrackUse::Since1920, 25.0, nmra),
                (TrackUse::Before1920, 23.0, nmra),
            ]
        );
    }

    #[test]
    fn every_size_has_a_gauge_and_a_distance_with_their_origin() {
        for size in NominalSize::all() {
            let gauges = size.gauges();
            assert!(!gauges.is_empty(), "{}", size.name());
            assert_eq!(gauges[0].name, size.name());
            assert!(!size.track_distances().is_empty(), "{}", size.name());
            assert_eq!(NominalSize::of(size.scale().unwrap()), Some(size));
        }
    }

    #[test]
    fn the_shift_of_an_easement_belongs_to_the_nearest_gauge() {
        let mm = Length::from_millimetres;
        for (gauge, shift) in [
            (16.5, Some(9.0)),
            (16.0, Some(9.0)),
            (20.0, None),
            (6.5, Some(3.0)),
        ] {
            let found = EasementShift::of(mm(gauge));
            assert_eq!(found.map(|one| one.shift), shift.map(mm), "{gauge}");
            assert!(found.is_none_or(|one| one.standard == Standard::NEM_113));
        }
    }

    #[test]
    fn a_scale_is_found_by_its_ratio() {
        let name = |ratio| NominalSize::of(Scale::new(ratio).unwrap()).map(NominalSize::name);
        assert_eq!(name(87.0), Some("H0"));
        assert_eq!(name(87.1), Some("HO"));
        assert_eq!(name(76.0), None);
        assert!(size("HO").is_american());
        assert!(!size("H0").is_american());
    }
}
