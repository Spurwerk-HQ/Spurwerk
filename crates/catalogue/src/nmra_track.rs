// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track by the National Model Railroad Association (R-LIB-3).

use spwk_shared_kernel::api::Length;

use crate::standard::LineKind;
use crate::standard::Standard;
use crate::standard::StandardGauge;
use crate::standard::TrackDistance;
use crate::standard::TrackUse;

const MILLIMETRES_PER_INCH: f64 = 25.4;
const MILLIMETRES_PER_FOOT: f64 = 304.8;

/// The target gauges in inches, each with the number behind the colon of its scale and its name.
const GAUGES: [(f64, &str, LineKind, f64); 26] = [
    (220.0, "Z", LineKind::Standard, 0.259),
    (160.0, "N", LineKind::Standard, 0.355),
    (160.0, "Nn3", LineKind::Inches(36), 0.258),
    (160.0, "Nn2", LineKind::Inches(24), 0.179),
    (120.0, "TT", LineKind::Standard, 0.473),
    (120.0, "TTn42", LineKind::Inches(42), 0.355),
    (120.0, "TTn3", LineKind::Inches(36), 0.302),
    (87.1, "HO", LineKind::Standard, 0.651),
    (87.1, "HOn3", LineKind::Inches(36), 0.415),
    (87.1, "HOn2", LineKind::Inches(24), 0.278),
    (76.2, "OO", LineKind::Standard, 0.752),
    (64.0, "S", LineKind::Standard, 0.885),
    (64.0, "Sn3", LineKind::Inches(36), 0.565),
    (64.0, "Sn2", LineKind::Inches(24), 0.415),
    (48.0, "O", LineKind::Standard, 1.252),
    (48.0, "On3", LineKind::Inches(36), 0.752),
    (48.0, "On30", LineKind::Inches(30), 0.651),
    (48.0, "On2", LineKind::Inches(24), 0.502),
    (32.0, "LS", LineKind::Any, 1.772),
    (29.0, "LS", LineKind::Any, 1.772),
    (24.0, "LS", LineKind::Any, 1.772),
    (22.5, "LS", LineKind::Any, 1.772),
    (20.3, "F", LineKind::Standard, 2.783),
    (20.3, "Fn3", LineKind::Inches(36), 1.772),
    (16.0, "3/4\"", LineKind::Standard, 3.502),
    (12.0, "1\"", LineKind::Standard, 4.752),
];

/// The least distances of the prototype between straight tracks in feet.
const DISTANCES: [(TrackUse, f64); 3] = [
    (TrackUse::Since1969, 14.0),
    (TrackUse::Since1920, 13.0),
    (TrackUse::Before1920, 12.0),
];

/// The gauges for the scale with `ratio` behind the colon, from the widest down.
pub(crate) fn gauges(ratio: f64) -> impl Iterator<Item = StandardGauge> {
    let gauges = GAUGES.iter();
    let gauges = gauges.filter(move |(scale, ..)| scale.total_cmp(&ratio).is_eq());
    gauges.map(|(_, name, line, inches)| StandardGauge {
        name: (*name).to_owned(),
        line: *line,
        gauge: Length::from_millimetres(inches * MILLIMETRES_PER_INCH),
        standard: Standard::NMRA_S_3_2,
    })
}

/// The least distances between straight tracks for the scale with `ratio` behind the colon, the
/// widest first.
pub(crate) fn track_distances(ratio: f64) -> impl Iterator<Item = TrackDistance> {
    let distances = DISTANCES.into_iter();
    distances.map(move |(track_use, feet)| TrackDistance {
        track_use,
        distance: Length::from_millimetres(feet * MILLIMETRES_PER_FOOT / ratio),
        standard: Standard::NMRA_RP_7_1,
    })
}
